use std::{
    env, fs, io,
    io::{Read, Write},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::{
        Mutex, MutexGuard, PoisonError,
        mpsc::{self, Receiver},
    },
    thread,
    time::{Duration, Instant},
};

use serde_json::{Value, json};

use super::{EARLIER_CHARACTERS, Failure, Fit, OUT_OF_CREDIT_REST, Request};
use crate::tools::{Job, Toolbox};

const ANSWER_TIMEOUT: Duration = Duration::from_mins(20);
const CHECK_TIMEOUT: Duration = Duration::from_secs(30);
const OUTPUT_TIMEOUT: Duration = Duration::from_secs(5);
const POLL_PAUSE: Duration = Duration::from_millis(50);
const CODEX_TOOL_SECONDS: u16 = 300;
const WORKSPACE_PREFIX: &str = "agent-";
const API_KEY_VARIABLES: [&str; 4] = [
    "ANTHROPIC_API_KEY",
    "ANTHROPIC_AUTH_TOKEN",
    "OPENAI_API_KEY",
    "CODEX_API_KEY",
];
const CODEX_FEATURES_OFF: [&str; 13] = [
    "shell_tool",
    "unified_exec",
    "view_image",
    "image_generation",
    "apps",
    "plugins",
    "hooks",
    "memories",
    "goals",
    "browser_use",
    "computer_use",
    "in_app_browser",
    "skill_search",
];

struct Tool {
    program: &'static str,
    sign_in: &'static str,
}

const CLAUDE_CODE: Tool = Tool {
    program: "claude",
    sign_in: "claude auth login",
};

const CODEX: Tool = Tool {
    program: "codex",
    sign_in: "codex login",
};

struct Finished {
    succeeded: bool,
    output: String,
    errors: String,
}

pub fn check_claude_code() -> Result<(), Failure> {
    CLAUDE_CODE.check(&["auth", "status"])
}

pub fn check_codex() -> Result<(), Failure> {
    CODEX.check(&["login", "status"])
}

pub fn ask_claude_code(request: &Request, toolbox: &Toolbox) -> Result<String, Failure> {
    let workspace = Workspace::create(request, toolbox)?;
    let (model, effort) = match request.fit {
        Fit::Teaching => ("opus", "medium"),
        Fit::Quick => ("haiku", "low"),
    };
    let (web_tools, allowed_tools) = match toolbox.job {
        Job::Chat(_) => ("WebSearch", "WebSearch,mcp__studyslime"),
        Job::Preparing { .. } => ("", "mcp__studyslime"),
        Job::Sorting => ("", ""),
    };
    let transcript = request.transcript(toolbox, EARLIER_CHARACTERS)?;
    let mut command = CLAUDE_CODE.command()?;
    command
        .current_dir(&workspace.empty_folder)
        .args(["--print", "--output-format", "json"])
        .args(["--model", model, "--effort", effort])
        .args(["--no-session-persistence", "--disable-slash-commands"])
        .args(["--setting-sources", "", "--strict-mcp-config"])
        .arg("--mcp-config")
        .arg(&workspace.tools_file)
        .arg("--system-prompt-file")
        .arg(&workspace.instructions_file)
        .args(["--tools", web_tools]);
    if !allowed_tools.is_empty() {
        command.args(["--allowedTools", allowed_tools]);
    }
    let finished = run(command, &transcript, ANSWER_TIMEOUT)?;
    let Ok(reply) = serde_json::from_str::<Value>(&finished.output) else {
        return Err(CLAUDE_CODE.failed(&format!("{} {}", finished.output, finished.errors)));
    };
    let answer = reply
        .get("result")
        .and_then(Value::as_str)
        .unwrap_or_default();
    if !finished.succeeded || reply.get("is_error").and_then(Value::as_bool) != Some(false) {
        return Err(CLAUDE_CODE.failed(answer));
    }
    match reply.get("stop_reason").and_then(Value::as_str) {
        Some("refusal") => Err(Failure::Permanent(
            "declined to answer this message.".to_owned(),
        )),
        Some("max_tokens") => Err(Failure::Permanent(
            "ran out of room before finishing its answer.".to_owned(),
        )),
        _ => written(answer),
    }
}

pub fn ask_codex(request: &Request, toolbox: &Toolbox) -> Result<String, Failure> {
    let workspace = Workspace::create(request, toolbox)?;
    let effort = match request.fit {
        Fit::Teaching => "medium",
        Fit::Quick => "low",
    };
    let transcript = request.transcript(toolbox, EARLIER_CHARACTERS)?;
    let web_search = if matches!(toolbox.job, Job::Chat(_)) {
        "live"
    } else {
        "disabled"
    };
    let mut settings = vec![
        ("model_reasoning_effort", json!(effort)),
        (
            "model_instructions_file",
            json!(workspace.instructions_file),
        ),
        ("project_doc_max_bytes", json!(0)),
        ("skills.include_instructions", json!(false)),
        ("skills.bundled.enabled", json!(false)),
        ("agents.enabled", json!(false)),
        ("web_search", json!(web_search)),
        ("approval_policy", json!("never")),
    ];
    if let Some(server) = &workspace.server {
        settings.extend([
            ("mcp_servers.studyslime.command", json!(server.app)),
            ("mcp_servers.studyslime.args", json!(server.arguments)),
            ("mcp_servers.studyslime.required", json!(true)),
            (
                "mcp_servers.studyslime.tool_timeout_sec",
                json!(CODEX_TOOL_SECONDS),
            ),
            (
                "mcp_servers.studyslime.default_tools_approval_mode",
                json!("approve"),
            ),
        ]);
    }
    let mut command = CODEX.command()?;
    command
        .current_dir(&workspace.empty_folder)
        .args(["exec", "--json", "--ephemeral", "--skip-git-repo-check"])
        .args(["--ignore-user-config", "--ignore-rules"])
        .args(["--sandbox", "read-only"]);
    for (name, value) in settings {
        command.arg("--config").arg(format!("{name}={value}"));
    }
    for feature in CODEX_FEATURES_OFF {
        command
            .arg("--config")
            .arg(format!("features.{feature}=false"));
    }
    command.arg("-");
    let finished = run(command, &transcript, ANSWER_TIMEOUT)?;

    let mut answer = String::new();
    let mut problem = finished.errors;
    for event in finished
        .output
        .lines()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
    {
        let text = |path| event.pointer(path).and_then(Value::as_str);
        match (text("/type"), text("/item/type")) {
            (Some("item.completed"), Some("agent_message")) => {
                text("/item/text")
                    .unwrap_or_default()
                    .clone_into(&mut answer);
            }
            (Some("error"), _) => text("/message")
                .unwrap_or_default()
                .clone_into(&mut problem),
            (Some("turn.failed"), _) => text("/error/message")
                .unwrap_or_default()
                .clone_into(&mut problem),
            _ => {}
        }
    }
    if finished.succeeded {
        written(&answer)
    } else {
        Err(CODEX.failed(&problem))
    }
}

fn written(answer: &str) -> Result<String, Failure> {
    if answer.trim().is_empty() {
        Err(Failure::Temporary("sent an empty answer.".to_owned()))
    } else {
        Ok(answer.to_owned())
    }
}

impl Tool {
    fn command(&self) -> Result<Command, Failure> {
        let folders = program_folders();
        let names = if cfg!(windows) {
            vec![
                format!("{}.exe", self.program),
                format!("{}.cmd", self.program),
            ]
        } else {
            vec![self.program.to_owned()]
        };
        let program = folders
            .iter()
            .flat_map(|folder| names.iter().map(|name| folder.join(name)))
            .find(|path| path.is_file())
            .ok_or_else(|| {
                Failure::Permanent(
                    "isn't installed on this computer. Install it, then try again.".to_owned(),
                )
            })?;
        let mut command = Command::new(program);
        for variable in API_KEY_VARIABLES {
            command.env_remove(variable);
        }
        if let Ok(path) = env::join_paths(folders) {
            command.env("PATH", path);
        }
        Ok(command)
    }

    fn check(&self, arguments: &[&str]) -> Result<(), Failure> {
        let mut command = self.command()?;
        command.args(arguments);
        if run(command, "", CHECK_TIMEOUT)?.succeeded {
            Ok(())
        } else {
            Err(self.signed_out())
        }
    }

    fn signed_out(&self) -> Failure {
        Failure::Permanent(format!(
            "isn't signed in. Run “{}” in a terminal, then try again.",
            self.sign_in
        ))
    }

    fn failed(&self, message: &str) -> Failure {
        let lowercase = message.to_lowercase();
        let mentions = |phrases: &[&str]| phrases.iter().any(|phrase| lowercase.contains(phrase));
        if mentions(&["hit your", "usage limit", "limit reached", "credit"]) {
            Failure::Resting(
                OUT_OF_CREDIT_REST,
                "has reached its usage limit.".to_owned(),
            )
        } else if mentions(&["not logged in", "/login", "401", "sign in", "log in"]) {
            self.signed_out()
        } else {
            let summary: String = message.trim().chars().take(200).collect();
            Failure::Temporary(format!("stopped with an error: {summary}"))
        }
    }
}

fn program_folders() -> Vec<PathBuf> {
    let mut folders: Vec<PathBuf> =
        env::var_os("PATH").map_or_else(Vec::new, |path| env::split_paths(&path).collect());
    if let Some(home) = env::home_dir() {
        folders.extend(
            [
                ".local/bin",
                ".bun/bin",
                ".npm-global/bin",
                "AppData/Roaming/npm",
            ]
            .map(|folder| home.join(folder)),
        );
        if let Ok(versions) = fs::read_dir(home.join(".nvm/versions/node")) {
            folders.extend(versions.flatten().map(|version| version.path().join("bin")));
        }
    }
    folders.extend(["/opt/homebrew/bin", "/usr/local/bin"].map(PathBuf::from));
    folders
}

struct Workspace {
    folder: PathBuf,
    empty_folder: PathBuf,
    instructions_file: PathBuf,
    tools_file: PathBuf,
    server: Option<Server>,
}

struct Server {
    app: PathBuf,
    arguments: Vec<String>,
}

impl Workspace {
    fn create(request: &Request, toolbox: &Toolbox) -> Result<Self, Failure> {
        let job = match toolbox.job {
            Job::Chat(id) => Some(("chat", id, None)),
            Job::Preparing {
                resource_id,
                last_page,
            } => Some(("notes", resource_id, Some(last_page))),
            Job::Sorting => None,
        };
        let name = job.map_or_else(
            || "import".to_owned(),
            |(kind, id, _)| format!("{kind}-{id}"),
        );
        let folder = toolbox
            .database
            .with_file_name(format!("{WORKSPACE_PREFIX}{name}"));
        let server = match job {
            Some((kind, id, last_page)) => Some(Server {
                app: env::current_exe().map_err(|_| no_workspace())?,
                arguments: [
                    "serve-tools".to_owned(),
                    toolbox.database.to_string_lossy().into_owned(),
                    kind.to_owned(),
                    id.to_string(),
                ]
                .into_iter()
                .chain(last_page.map(|page| page.to_string()))
                .collect(),
            }),
            None => None,
        };
        let workspace = Self {
            empty_folder: folder.join("empty"),
            instructions_file: folder.join("instructions.md"),
            tools_file: folder.join("tools.json"),
            server,
            folder,
        };
        workspace.fill(request).map_err(|_| no_workspace())?;
        Ok(workspace)
    }

    fn fill(&self, request: &Request) -> io::Result<()> {
        fs::create_dir_all(&self.empty_folder)?;
        fs::write(&self.instructions_file, &request.instructions)?;
        let servers = self.server.as_ref().map_or_else(
            || json!({}),
            |Server { app, arguments }| {
                json!({
                    "studyslime": { "type": "stdio", "command": app, "args": arguments },
                })
            },
        );
        fs::write(
            &self.tools_file,
            json!({ "mcpServers": servers }).to_string(),
        )
    }
}

impl Drop for Workspace {
    fn drop(&mut self) {
        if let Err(error) = fs::remove_dir_all(&self.folder) {
            eprintln!("Couldn't remove {}: {error}", self.folder.display());
        }
    }
}

fn no_workspace() -> Failure {
    Failure::Permanent("couldn't start because the app data folder isn't writable.".to_owned())
}

struct Processes {
    ids: Vec<u32>,
    is_closing: bool,
}

static PROCESSES: Mutex<Processes> = Mutex::new(Processes {
    ids: Vec::new(),
    is_closing: false,
});

fn processes() -> MutexGuard<'static, Processes> {
    PROCESSES.lock().unwrap_or_else(PoisonError::into_inner)
}

struct Running(u32);

impl Running {
    fn start(command: &mut Command) -> Result<(Child, Self), Failure> {
        let mut processes = processes();
        if processes.is_closing {
            return Err(Failure::Permanent(
                "was stopped because StudySlime is closing.".to_owned(),
            ));
        }
        let child = command.spawn().map_err(|_| broken())?;
        let id = child.id();
        processes.ids.push(id);
        drop(processes);
        Ok((child, Self(id)))
    }
}

impl Drop for Running {
    fn drop(&mut self) {
        processes().ids.retain(|id| *id != self.0);
    }
}

pub fn stop_all() {
    let mut processes = processes();
    processes.is_closing = true;
    for id in &processes.ids {
        if let Err(error) = stop(*id) {
            eprintln!("Couldn't stop agent process {id}: {error}");
        }
    }
}

pub fn clear_workspaces(directory: &Path) -> io::Result<()> {
    for entry in fs::read_dir(directory)? {
        let entry = entry?;
        if entry
            .file_name()
            .to_string_lossy()
            .starts_with(WORKSPACE_PREFIX)
        {
            fs::remove_dir_all(entry.path())?;
        }
    }
    Ok(())
}

fn run(mut command: Command, input: &str, timeout: Duration) -> Result<Finished, Failure> {
    let started = Instant::now();
    command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    detach(&mut command);
    let (mut child, _running) = Running::start(&mut command)?;
    let output = read_in_background(child.stdout.take());
    let errors = read_in_background(child.stderr.take());
    let mut stdin = child.stdin.take().ok_or_else(broken)?;
    let input = input.to_owned();
    let writer = thread::spawn(move || stdin.write_all(input.as_bytes()));

    let status = loop {
        if let Some(status) = child.try_wait().map_err(|_| broken())? {
            break status;
        }
        if started.elapsed() > timeout {
            stop(child.id())
                .and_then(|()| child.wait())
                .map_err(|_| broken())?;
            return Err(Failure::Permanent(
                "took too long, so it was stopped.".to_owned(),
            ));
        }
        thread::sleep(POLL_PAUSE);
    };
    let sent = writer.join().is_ok_and(|result| result.is_ok());
    Ok(Finished {
        succeeded: status.success() && sent,
        output: output.recv_timeout(OUTPUT_TIMEOUT).map_err(|_| broken())?,
        errors: errors.recv_timeout(OUTPUT_TIMEOUT).map_err(|_| broken())?,
    })
}

fn broken() -> Failure {
    Failure::Temporary("couldn't be started or stopped unexpectedly.".to_owned())
}

fn read_in_background(source: Option<impl Read + Send + 'static>) -> Receiver<String> {
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || {
        let mut content = Vec::new();
        if let Some(mut source) = source
            && source.read_to_end(&mut content).is_ok()
        {
            sender
                .send(String::from_utf8_lossy(&content).into_owned())
                .ok();
        }
    });
    receiver
}

#[cfg(unix)]
fn detach(command: &mut Command) {
    use std::os::unix::process::CommandExt;

    command.process_group(0);
}

#[cfg(windows)]
fn detach(command: &mut Command) {
    use std::os::windows::process::CommandExt;

    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    command.creation_flags(CREATE_NO_WINDOW);
}

fn stop(process_id: u32) -> io::Result<()> {
    let mut command = if cfg!(windows) {
        let mut command = Command::new("taskkill");
        command.args(["/T", "/F", "/PID", &process_id.to_string()]);
        command
    } else {
        let mut command = Command::new("kill");
        command.args(["-KILL", &format!("-{process_id}")]);
        command
    };
    detach(&mut command);
    command.output().map(drop)
}
