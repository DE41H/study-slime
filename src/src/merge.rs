struct Change<'a> {
    start: usize,
    end: usize,
    text: &'a str,
}

impl<'a> Change<'a> {
    fn between(base: &str, changed: &'a str) -> Self {
        let start = base
            .char_indices()
            .zip(changed.chars())
            .find(|((_, old), new)| old != new)
            .map_or_else(|| base.len().min(changed.len()), |((at, _), _)| at);
        let (_, base_rest) = base.split_at(start);
        let (_, changed_rest) = changed.split_at(start);
        let same_ending: usize = base_rest
            .chars()
            .rev()
            .zip(changed_rest.chars().rev())
            .take_while(|(old, new)| old == new)
            .map(|(character, _)| character.len_utf8())
            .sum();
        let (text, _) = changed_rest.split_at(changed_rest.len().saturating_sub(same_ending));
        Self {
            start,
            end: base.len().saturating_sub(same_ending),
            text,
        }
    }

    fn within(&self, base: &str, start: usize, end: usize) -> String {
        [
            part(base, start, self.start),
            self.text,
            part(base, self.end, end),
        ]
        .concat()
    }
}

fn part(text: &str, start: usize, end: usize) -> &str {
    text.get(start..end).unwrap_or_default()
}

pub fn merged(base: &str, stored: &str, typed: &str) -> String {
    if stored == base || stored == typed {
        return typed.to_owned();
    }
    let theirs = Change::between(base, stored);
    let mine = Change::between(base, typed);
    let start = theirs.start.min(mine.start);
    let end = theirs.end.max(mine.end);
    let middle = if mine.end <= theirs.start && mine.start < theirs.end {
        [mine.text, part(base, mine.end, theirs.start), theirs.text].concat()
    } else if theirs.end <= mine.start && theirs.start < mine.end {
        [theirs.text, part(base, theirs.end, mine.start), mine.text].concat()
    } else {
        format!(
            "{}\n\n{}",
            mine.within(base, start, end),
            theirs.within(base, start, end)
        )
    };
    [part(base, 0, start), &middle, part(base, end, base.len())].concat()
}
