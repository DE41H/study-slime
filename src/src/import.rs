use std::{
    collections::HashSet,
    fs, io,
    path::{Path, PathBuf},
};

use diesel::SqliteConnection;
use serde::{Deserialize, Serialize};

use crate::{
    database::{self, Problem},
    library::{self, LARGEST_RESOURCE, NewResource},
    media_type,
    providers::{Fit, Request, Router},
    tools::{Job, Toolbox},
};

const INSTRUCTIONS: &str = include_str!("import.md");
const DOCUMENT_EXTENSIONS: [&str; 9] = [
    "pdf", "md", "markdown", "txt", "tex", "rst", "html", "htm", "ipynb",
];
const SKIPPED_FOLDERS: [&str; 4] = ["node_modules", "__pycache__", "site-packages", "venv"];
const MOST_FILES: usize = 2000;
const FILES_PER_REQUEST: usize = 150;

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct FoundFile {
    path: String,
    shown_path: String,
}

#[derive(Serialize)]
struct FoundSubject {
    name: String,
    files: Vec<FoundFile>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Scan {
    subjects: Vec<FoundSubject>,
    files_seen: usize,
    unreadable: usize,
}

#[derive(Default)]
struct Search {
    files: Vec<FoundFile>,
    unreadable: usize,
}

#[derive(Deserialize)]
struct Sorted {
    subjects: Vec<SortedSubject>,
}

#[derive(Deserialize)]
struct SortedSubject {
    name: String,
    files: Vec<usize>,
}

#[derive(Deserialize)]
pub struct ChosenSubject {
    name: String,
    paths: Vec<PathBuf>,
}

#[derive(Serialize)]
pub struct Imported {
    added: usize,
    problems: Vec<String>,
}

pub fn scan(database: PathBuf, router: &Router, folder: &Path) -> Result<Scan, Problem> {
    let connection = &mut database::open(&database)?;
    let agent_ids = library::agent_ids(connection)?;
    let stored = library::stored_files(connection)?;
    let Search { files, unreadable } = find_documents(folder, &stored)?;
    let mut names = library::subjects(connection)?
        .into_iter()
        .map(|subject| subject.name)
        .collect::<Vec<_>>();
    let toolbox = Toolbox {
        database,
        job: Job::Sorting,
    };
    let mut subjects = Vec::<FoundSubject>::new();
    for batch in files.chunks(FILES_PER_REQUEST) {
        let request = Request {
            instructions: INSTRUCTIONS.to_owned(),
            earlier: Vec::new(),
            question: list_files(&names, batch),
            fit: Fit::Quick,
            needs_pictures: false,
        };
        let ask = || router.reply(&agent_ids, &request, &toolbox);
        let sorted = match read_answer(&ask()?.answer, batch) {
            Some(sorted) => sorted,
            None => read_answer(&ask()?.answer, batch)
                .ok_or("The agent's answer couldn't be read. Try again.")?,
        };
        for subject in sorted {
            if !names.contains(&subject.name) {
                names.push(subject.name.clone());
            }
            match subjects.iter_mut().find(|other| other.name == subject.name) {
                Some(other) => other.files.extend(subject.files),
                None => subjects.push(subject),
            }
        }
    }
    Ok(Scan {
        subjects,
        files_seen: files.len(),
        unreadable,
    })
}

fn find_documents(folder: &Path, stored: &HashSet<(String, i64)>) -> Result<Search, Problem> {
    fs::read_dir(folder).map_err(|error| format!("That folder can't be opened. ({error})"))?;
    let root = folder.parent().unwrap_or(folder);
    let mut search = Search::default();
    let mut waiting = vec![folder.to_owned()];
    while let Some(current) = waiting.pop() {
        let Ok(entries) = fs::read_dir(&current).and_then(Iterator::collect::<io::Result<Vec<_>>>)
        else {
            search.unreadable = search.unreadable.saturating_add(1);
            continue;
        };
        for entry in entries {
            let name = entry.file_name().to_string_lossy().into_owned();
            let path = entry.path();
            let Ok(kind) = entry.file_type() else {
                search.unreadable = search.unreadable.saturating_add(1);
                continue;
            };
            if name.starts_with('.') {
                continue;
            }
            if kind.is_dir() {
                if !SKIPPED_FOLDERS.contains(&name.as_str()) {
                    waiting.push(path);
                }
                continue;
            }
            if !kind.is_file()
                || !DOCUMENT_EXTENSIONS.contains(&media_type::extension(&name).as_str())
            {
                continue;
            }
            let size = entry.metadata().ok().map(|details| details.len());
            let (Some(size), Some(full_path)) = (size, path.to_str()) else {
                search.unreadable = search.unreadable.saturating_add(1);
                continue;
            };
            let is_usable = usize::try_from(size).is_ok_and(|size| size <= LARGEST_RESOURCE);
            let is_stored = i64::try_from(size).is_ok_and(|size| stored.contains(&(name, size)));
            if size == 0 || !is_usable || is_stored {
                continue;
            }
            search.files.push(FoundFile {
                path: full_path.to_owned(),
                shown_path: path
                    .strip_prefix(root)
                    .unwrap_or(&path)
                    .to_string_lossy()
                    .into_owned(),
            });
            if search.files.len() > MOST_FILES {
                return Err(format!(
                    "That folder has more than {MOST_FILES} documents. Choose a smaller one."
                )
                .into());
            }
        }
    }
    search
        .files
        .sort_unstable_by(|one, other| one.shown_path.cmp(&other.shown_path));
    Ok(search)
}

fn list_files(names: &[String], files: &[FoundFile]) -> String {
    let subjects = if names.is_empty() {
        "none yet".to_owned()
    } else {
        names.join("; ")
    };
    let files = (1_usize..)
        .zip(files)
        .map(|(number, file)| {
            format!(
                "{number}. {}",
                file.shown_path.replace(char::is_control, " ")
            )
        })
        .collect::<Vec<_>>()
        .join("\n");
    format!("Existing subjects: {subjects}\n\nFiles:\n{files}")
}

fn read_answer(answer: &str, files: &[FoundFile]) -> Option<Vec<FoundSubject>> {
    let json = answer.get(answer.find('{')?..=answer.rfind('}')?)?;
    let sorted = serde_json::from_str::<Sorted>(json).ok()?;
    let mut taken = HashSet::new();
    let mut subjects = Vec::new();
    for subject in sorted.subjects {
        let name = library::valid_name(&subject.name).ok()?.to_owned();
        let mut chosen = Vec::new();
        for number in subject.files {
            let file = files.get(number.checked_sub(1)?)?;
            if taken.insert(number) {
                chosen.push(file.clone());
            }
        }
        if !chosen.is_empty() {
            subjects.push(FoundSubject {
                name,
                files: chosen,
            });
        }
    }
    Some(subjects)
}

pub fn add(connection: &mut SqliteConnection, chosen: &[ChosenSubject]) -> Imported {
    let mut imported = Imported {
        added: 0,
        problems: Vec::new(),
    };
    for subject in chosen {
        for path in &subject.paths {
            match add_file(connection, &subject.name, path) {
                Ok(()) => imported.added = imported.added.saturating_add(1),
                Err(Problem(problem)) => imported
                    .problems
                    .push(format!("{}: {problem}", path.display())),
            }
        }
    }
    imported
}

fn add_file(connection: &mut SqliteConnection, subject: &str, path: &Path) -> Result<(), Problem> {
    let name = path
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .ok_or("This is not a file.")?;
    let content = fs::read(path).map_err(|error| format!("It can't be read. ({error})"))?;
    connection.immediate_transaction(|connection| {
        let subject_id = match library::subject_id_named(connection, subject)? {
            Some(id) => id,
            None => library::add_subject(connection, subject)?,
        };
        library::add_resource(
            connection,
            &NewResource {
                subject_id,
                name: &name,
                media_type: &media_type::of_file(&name, "", &content),
                added_by: "you",
                content: &content,
            },
        )?;
        Ok(())
    })
}
