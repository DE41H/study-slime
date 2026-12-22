mod api;
mod installed;
pub mod mcp;

pub use installed::{clear_workspaces, stop_all as stop_agents};

use std::{
    collections::HashMap,
    sync::{Mutex, PoisonError},
    thread,
    time::{Duration, Instant},
};

use keyring::Entry;

use crate::{database::Problem, tools::Toolbox};

const EARLIER_CHARACTERS: usize = 30_000;
const KEYCHAIN_SERVICE: &str = "StudySlime";
const RETRY_PAUSES: [Duration; 2] = [Duration::from_secs(1), Duration::from_secs(3)];
const RATE_LIMIT_REST: Duration = Duration::from_mins(1);
const OUT_OF_CREDIT_REST: Duration = Duration::from_hours(1);

pub struct Turn {
    pub question: String,
    pub answer: String,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Fit {
    Teaching,
    Quick,
}

pub struct Request {
    pub instructions: String,
    pub earlier: Vec<Turn>,
    pub question: String,
    pub fit: Fit,
    pub needs_pictures: bool,
}

impl Request {
    fn transcript(&self, toolbox: &Toolbox, earlier_characters: usize) -> Result<String, Failure> {
        let changes = toolbox
            .saved_changes()
            .map_err(|Problem(error)| Failure::Permanent(format!("couldn't start. {error}")))?;
        let question = if changes.is_empty() {
            self.question.clone()
        } else {
            format!(
                "{}\n\nYou were cut off while answering this message before. These changes are already saved, so don't repeat them:\n\n{changes}",
                self.question
            )
        };
        let recent = self.recent_turns(earlier_characters);
        if recent.is_empty() {
            return Ok(question);
        }
        let earlier: String = recent
            .iter()
            .flat_map(|turn| {
                [
                    "Student: ",
                    &turn.question,
                    "\n\nYou: ",
                    &turn.answer,
                    "\n\n",
                ]
            })
            .collect();
        Ok(format!(
            "The chat so far:\n\n{earlier}Answer the student's new message:\n\n{question}"
        ))
    }

    fn recent_turns(&self, most_characters: usize) -> &[Turn] {
        let mut remaining = most_characters;
        let kept = self
            .earlier
            .iter()
            .rev()
            .enumerate()
            .take_while(|(index, turn)| {
                let size = turn
                    .question
                    .chars()
                    .count()
                    .saturating_add(turn.answer.chars().count());
                let fits = *index == 0 || size <= remaining;
                remaining = remaining.saturating_sub(size);
                fits
            })
            .count();
        let (_, recent) = self
            .earlier
            .split_at(self.earlier.len().saturating_sub(kept));
        recent
    }
}

pub struct Reply {
    pub agent_name: String,
    pub answer: String,
}

pub struct Unanswered {
    pub problem: String,
    pub rest: Option<Duration>,
}

impl From<Problem> for Unanswered {
    fn from(Problem(problem): Problem) -> Self {
        Self {
            problem,
            rest: None,
        }
    }
}

impl From<Unanswered> for Problem {
    fn from(unanswered: Unanswered) -> Self {
        Self(unanswered.problem)
    }
}

pub struct Provider {
    pub id: &'static str,
    pub name: &'static str,
    pub needs_key: bool,
    backend: Backend,
    teaching_rank: u8,
    quick_rank: u8,
}

enum Backend {
    ClaudeCode,
    Codex,
    Ollama,
    Online(api::Service),
}

enum Failure {
    Temporary(String),
    Permanent(String),
    Resting(Duration, String),
}

impl Failure {
    fn reason(&self) -> &str {
        match self {
            Self::Temporary(reason) | Self::Permanent(reason) | Self::Resting(_, reason) => reason,
        }
    }
}

pub const PROVIDERS: &[Provider] = &[
    Provider {
        id: "claude-code",
        name: "Claude Code",
        needs_key: false,
        backend: Backend::ClaudeCode,
        teaching_rank: 1,
        quick_rank: 1,
    },
    Provider {
        id: "codex",
        name: "Codex",
        needs_key: false,
        backend: Backend::Codex,
        teaching_rank: 2,
        quick_rank: 2,
    },
    Provider {
        id: "ollama",
        name: "Ollama",
        needs_key: false,
        backend: Backend::Ollama,
        teaching_rank: 3,
        quick_rank: 3,
    },
    Provider {
        id: "anthropic",
        name: "Claude",
        needs_key: true,
        backend: Backend::Online(api::ANTHROPIC),
        teaching_rank: 1,
        quick_rank: 1,
    },
    Provider {
        id: "openai",
        name: "OpenAI",
        needs_key: true,
        backend: Backend::Online(api::OPENAI),
        teaching_rank: 2,
        quick_rank: 3,
    },
    Provider {
        id: "gemini",
        name: "Google Gemini",
        needs_key: true,
        backend: Backend::Online(api::GEMINI),
        teaching_rank: 3,
        quick_rank: 2,
    },
    Provider {
        id: "mistral",
        name: "Mistral",
        needs_key: true,
        backend: Backend::Online(api::MISTRAL),
        teaching_rank: 7,
        quick_rank: 6,
    },
    Provider {
        id: "deepseek",
        name: "DeepSeek",
        needs_key: true,
        backend: Backend::Online(api::DEEPSEEK),
        teaching_rank: 6,
        quick_rank: 7,
    },
    Provider {
        id: "xai",
        name: "xAI Grok",
        needs_key: true,
        backend: Backend::Online(api::XAI),
        teaching_rank: 5,
        quick_rank: 8,
    },
    Provider {
        id: "groq",
        name: "Groq",
        needs_key: true,
        backend: Backend::Online(api::GROQ),
        teaching_rank: 8,
        quick_rank: 5,
    },
    Provider {
        id: "openrouter",
        name: "OpenRouter",
        needs_key: true,
        backend: Backend::Online(api::OPENROUTER),
        teaching_rank: 4,
        quick_rank: 4,
    },
];

impl Provider {
    const fn rank(&self, fit: Fit) -> u8 {
        match fit {
            Fit::Teaching => self.teaching_rank,
            Fit::Quick => self.quick_rank,
        }
    }

    const fn reads_pictures(&self) -> bool {
        match &self.backend {
            Backend::ClaudeCode | Backend::Codex => true,
            Backend::Ollama => false,
            Backend::Online(service) => service.reads_pictures,
        }
    }

    fn ask(
        &self,
        key: &str,
        request: &Request,
        toolbox: &Toolbox,
        can_pass_on: bool,
    ) -> Result<String, Failure> {
        match &self.backend {
            Backend::ClaudeCode => retrying(|| installed::ask_claude_code(request, toolbox)),
            Backend::Codex => retrying(|| installed::ask_codex(request, toolbox)),
            Backend::Ollama => api::ask_ollama(request, toolbox, can_pass_on),
            Backend::Online(service) => service.ask(key, request, toolbox, can_pass_on),
        }
    }
}

struct Rest {
    key: String,
    started: Instant,
    length: Duration,
    reason: String,
}

#[derive(Default)]
pub struct Router {
    rests: Mutex<HashMap<&'static str, Rest>>,
}

impl Router {
    pub fn reply(
        &self,
        agent_ids: &[String],
        request: &Request,
        toolbox: &Toolbox,
    ) -> Result<Reply, Unanswered> {
        let mut providers: Vec<&Provider> = PROVIDERS
            .iter()
            .filter(|provider| agent_ids.iter().any(|id| id == provider.id))
            .collect();
        if providers.is_empty() {
            return Err(Problem::from("Add an AI provider in Settings, then try again.").into());
        }
        providers.retain(|provider| !request.needs_pictures || provider.reads_pictures());
        if providers.is_empty() {
            return Err(Problem::from(
                "Handwritten and scanned pages need Claude Code, Codex, or an online provider whose models can see pictures. Add one in Settings, then try again.",
            )
            .into());
        }
        providers.sort_by_key(|provider| (provider.needs_key, provider.rank(request.fit)));

        let mut problems = vec!["No agent could answer.".to_owned()];
        let mut rest: Option<Duration> = None;
        for (index, provider) in providers.iter().enumerate() {
            toolbox.check_running()?;
            let can_pass_on = providers
                .iter()
                .skip(index.saturating_add(1))
                .any(|other| other.reads_pictures());
            match self.ask(provider, request, toolbox, can_pass_on) {
                Ok(answer) if toolbox.is_finished()? => {
                    return Ok(Reply {
                        agent_name: provider.name.to_owned(),
                        answer,
                    });
                }
                Ok(_) => problems.push(format!(
                    "{} stopped before it finished these pages.",
                    provider.name
                )),
                Err(failure) => {
                    problems.push(format!("{} {}", provider.name, failure.reason()));
                    if let Failure::Resting(length, _) = failure {
                        rest = Some(rest.map_or(length, |shortest| shortest.min(length)));
                    }
                }
            }
        }
        Err(Unanswered {
            problem: problems.join(" "),
            rest,
        })
    }

    fn ask(
        &self,
        provider: &Provider,
        request: &Request,
        toolbox: &Toolbox,
        can_pass_on: bool,
    ) -> Result<String, Failure> {
        let key = if provider.needs_key {
            read_key(provider.id).map_err(Failure::Permanent)?
        } else {
            String::new()
        };
        if let Some(resting) = self.resting(provider.id, &key) {
            return Err(resting);
        }
        let answered = provider.ask(&key, request, toolbox, can_pass_on);
        if let Err(Failure::Resting(length, reason)) = &answered {
            self.rests
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .insert(
                    provider.id,
                    Rest {
                        key,
                        started: Instant::now(),
                        length: *length,
                        reason: reason.clone(),
                    },
                );
        }
        answered
    }

    fn resting(&self, provider_id: &str, key: &str) -> Option<Failure> {
        self.rests
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .get(provider_id)
            .filter(|rest| rest.key == key)
            .and_then(|rest| {
                let remaining = rest.length.checked_sub(rest.started.elapsed())?;
                Some(Failure::Resting(remaining, rest.reason.clone()))
            })
    }
}

fn retrying<T>(mut attempt: impl FnMut() -> Result<T, Failure>) -> Result<T, Failure> {
    for pause in RETRY_PAUSES {
        match attempt() {
            Err(Failure::Temporary(_)) => thread::sleep(pause),
            finished => return finished,
        }
    }
    attempt()
}

pub fn connect(provider_id: &str, api_key: Option<&str>) -> Result<(), String> {
    let provider = PROVIDERS
        .iter()
        .find(|provider| provider.id == provider_id)
        .ok_or("StudySlime doesn't know that AI provider.")?;
    let explain = |failure: Failure| format!("{} {}", provider.name, failure.reason());
    match &provider.backend {
        Backend::ClaudeCode => installed::check_claude_code().map_err(explain),
        Backend::Codex => installed::check_codex().map_err(explain),
        Backend::Ollama => api::check_ollama().map_err(explain),
        Backend::Online(service) => {
            let key = api_key.unwrap_or_default().trim();
            if key.is_empty() || !key.chars().all(|character| character.is_ascii_graphic()) {
                return Err(format!("Enter your {} API key.", provider.name));
            }
            service.check(key).map_err(explain)?;
            Entry::new(KEYCHAIN_SERVICE, provider.id)
                .and_then(|entry| entry.set_password(key))
                .map_err(|_| no_keychain())
        }
    }
}

pub fn disconnect(provider_id: &str) -> Result<(), String> {
    if !PROVIDERS
        .iter()
        .any(|provider| provider.id == provider_id && provider.needs_key)
    {
        return Ok(());
    }
    match Entry::new(KEYCHAIN_SERVICE, provider_id).and_then(|entry| entry.delete_credential()) {
        Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
        Err(_) => Err(no_keychain()),
    }
}

fn read_key(provider_id: &str) -> Result<String, String> {
    Entry::new(KEYCHAIN_SERVICE, provider_id)
        .and_then(|entry| entry.get_password())
        .map_err(|error| match error {
            keyring::Error::NoEntry => {
                "has no API key in the system keychain. Add it again in Settings.".to_owned()
            }
            _ => "couldn't be used because the system keychain is locked or missing.".to_owned(),
        })
}

fn no_keychain() -> String {
    "The system keychain, where API keys are kept, is locked or missing. Unlock or set it up, then try again."
        .to_owned()
}
