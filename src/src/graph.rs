use crate::library::Note;

fn prose(text: &str) -> impl Iterator<Item = &str> {
    text.split("```")
        .step_by(2)
        .flat_map(str::lines)
        .flat_map(|line| line.split('`').step_by(2))
}

pub fn links(text: &str) -> Vec<&str> {
    prose(text)
        .flat_map(|part| part.split("[[").skip(1))
        .filter_map(|rest| rest.split_once("]]"))
        .map(|(name, _)| name.trim())
        .collect()
}

pub fn is_named(note: &Note, name: &str) -> bool {
    note.name.to_lowercase() == name.trim().to_lowercase()
}

pub fn linked_note<'a>(notes: &'a [Note], name: &str, subject_id: i32) -> Option<&'a Note> {
    let named = || notes.iter().filter(|note| is_named(note, name));
    named()
        .find(|note| note.subject_id == subject_id)
        .or_else(|| named().next())
}

pub fn relinked(text: &str, old: &str, new: &str) -> String {
    let mut parts = text.split("[[");
    let mut changed = parts.next().unwrap_or_default().to_owned();
    for part in parts {
        changed.push_str("[[");
        match part.split_once("]]") {
            Some((name, rest)) if name.trim().to_lowercase() == old.to_lowercase() => {
                changed.push_str(new);
                changed.push_str("]]");
                changed.push_str(rest);
            }
            _ => changed.push_str(part),
        }
    }
    changed
}

pub fn with_links(text: &str, names: &[&str]) -> String {
    let links = names
        .iter()
        .map(|name| format!("[[{name}]]"))
        .collect::<Vec<_>>()
        .join(", ");
    let text = text.trim_end();
    let has_list = text
        .lines()
        .next_back()
        .is_some_and(|line| line.starts_with("Related: "));
    match (text.is_empty(), has_list) {
        (true, _) => format!("Related: {links}"),
        (false, true) => format!("{text}, {links}"),
        (false, false) => format!("{text}\n\nRelated: {links}"),
    }
}
