//! Default word comparison adapted from jsdiff 8.0.4 (BSD-3-Clause).
//! Retain LICENSES/jsdiff-BSD-3-Clause.txt and Diff-reference.json.
use super::{Budget, Limit};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kind {
    Keep,
    Remove,
    Add,
}
pub(super) struct Change {
    pub kind: Kind,
    pub text: String,
}
#[derive(Clone, Copy)]
struct Path {
    old: i32,
    last: Option<usize>,
}
struct Component {
    count: usize,
    kind: Kind,
    previous: Option<usize>,
}

pub(super) fn space(c: char) -> bool {
    matches!(
        c,
        '\t' | '\n' | '\u{b}' | '\u{c}' | '\r' | ' ' | '\u{a0}' | '\u{1680}' | '\u{2000}'
            ..='\u{200a}'
                | '\u{2028}'
                | '\u{2029}'
                | '\u{202f}'
                | '\u{205f}'
                | '\u{3000}'
                | '\u{feff}'
    )
}
fn word(c: char) -> bool {
    c.is_ascii_alphanumeric()
        || matches!(c, '_'|'\u{ad}'|'\u{c0}'..='\u{d6}'|
        '\u{d8}'..='\u{f6}'|'\u{f8}'..='\u{2c6}'|'\u{2c8}'..='\u{2d7}'|
        '\u{2de}'..='\u{2ff}'|'\u{1e00}'..='\u{1eff}')
}
fn tokens(text: &str, budget: &mut Budget) -> Result<Vec<String>, Limit> {
    budget.charge(text.len())?;
    let mut parts = Vec::<&str>::new();
    let mut iter = text.char_indices().peekable();
    while let Some((start, c)) = iter.next() {
        let category = if word(c) {
            0
        } else if space(c) {
            1
        } else {
            2
        };
        let mut end = start + c.len_utf8();
        if category != 2 {
            while let Some(&(at, next)) = iter.peek() {
                if (category == 0 && word(next)) || (category == 1 && space(next)) {
                    iter.next();
                    end = at + next.len_utf8();
                } else {
                    break;
                }
            }
        }
        parts.push(&text[start..end]);
    }
    let mut result = Vec::<String>::new();
    let mut previous: Option<&str> = None;
    for part in parts {
        if part.chars().any(space) {
            if let Some(last) = result.last_mut() {
                last.push_str(part);
            } else {
                result.push(part.into());
            }
        } else if let Some(prev) = previous.filter(|prev| prev.chars().any(space)) {
            if result.last().is_some_and(|last| last == prev) {
                result.last_mut().unwrap().push_str(part);
            } else {
                result.push(format!("{prev}{part}"));
            }
        } else {
            result.push(part.into());
        }
        previous = Some(part);
        if result.len() > 512 {
            return Err(Limit::Words);
        }
    }
    Ok(result)
}
fn component(
    path: &mut Path,
    kind: Kind,
    count: usize,
    arena: &mut Vec<Component>,
    budget: &mut Budget,
) -> Result<(), Limit> {
    budget.charge(1)?;
    let (count, previous) = if let Some(last) = path
        .last
        .map(|at| &arena[at])
        .filter(|last| last.kind == kind)
    {
        (last.count + count, last.previous)
    } else {
        (count, path.last)
    };
    arena.push(Component {
        count,
        kind,
        previous,
    });
    path.last = Some(arena.len() - 1);
    Ok(())
}
fn common(
    path: &mut Path,
    diagonal: i32,
    old: &[String],
    new: &[String],
    arena: &mut Vec<Component>,
    budget: &mut Budget,
) -> Result<i32, Limit> {
    let mut next = path.old - diagonal;
    let mut count = 0;
    while path.old + 1 < (old.len() as i32) && next + 1 < (new.len() as i32) {
        let a = &old[(path.old + 1) as usize];
        let b = &new[(next + 1) as usize];
        budget.charge(a.len() + b.len() + 1)?;
        if a.trim_matches(space) != b.trim_matches(space) {
            break;
        }
        path.old += 1;
        next += 1;
        count += 1;
    }
    if count > 0 {
        component(path, Kind::Keep, count, arena, budget)?;
    }
    Ok(next)
}
fn join(tokens: &[String]) -> String {
    tokens
        .iter()
        .enumerate()
        .map(|(at, token)| {
            if at == 0 {
                token.as_str()
            } else {
                token.trim_start_matches(space)
            }
        })
        .collect()
}
pub(super) fn compare(old: &str, new: &str, budget: &mut Budget) -> Result<Vec<Change>, Limit> {
    let old = tokens(old, budget)?;
    let new = tokens(new, budget)?;
    let maximum = old.len() + new.len();
    let center = maximum + 1;
    let index = |diagonal: i32| (center as i32 + diagonal) as usize;
    let mut arena = Vec::new();
    let mut seed = Path {
        old: -1,
        last: None,
    };
    let next = common(&mut seed, 0, &old, &new, &mut arena, budget)?;
    let mut best = vec![None; maximum * 2 + 3];
    best[center] = Some(seed);
    let mut done = if seed.old + 1 >= old.len() as i32 && next + 1 >= new.len() as i32 {
        Some(seed)
    } else {
        None
    };
    let mut minimum = -(maximum as i32);
    let mut upper = maximum as i32;
    'edits: for edits in 1..=maximum as i32 {
        if done.is_some() {
            break;
        }
        let mut diagonal = minimum.max(-edits);
        while diagonal <= upper.min(edits) {
            budget.charge(1)?;
            let removed = best[index(diagonal - 1)].take();
            let added = best[index(diagonal + 1)];
            let can_add = added.is_some_and(|path| {
                let at = path.old - diagonal;
                at >= 0 && at < new.len() as i32
            });
            let can_remove = removed.is_some_and(|path| path.old + 1 < old.len() as i32);
            if !can_add && !can_remove {
                best[index(diagonal)] = None;
                diagonal += 2;
                continue;
            }
            let adding = !can_remove || (can_add && removed.unwrap().old < added.unwrap().old);
            let mut path = if adding {
                added.unwrap()
            } else {
                removed.unwrap()
            };
            component(
                &mut path,
                if adding { Kind::Add } else { Kind::Remove },
                1,
                &mut arena,
                budget,
            )?;
            if !adding {
                path.old += 1;
            }
            let next = common(&mut path, diagonal, &old, &new, &mut arena, budget)?;
            if path.old + 1 >= old.len() as i32 && next + 1 >= new.len() as i32 {
                done = Some(path);
                break 'edits;
            }
            best[index(diagonal)] = Some(path);
            if path.old + 1 >= old.len() as i32 {
                upper = upper.min(diagonal - 1);
            }
            if next + 1 >= new.len() as i32 {
                minimum = minimum.max(diagonal + 1);
            }
            diagonal += 2;
        }
    }
    let mut at = done.ok_or(Limit::Work)?.last;
    let mut chain = Vec::new();
    while let Some(index) = at {
        let node = &arena[index];
        chain.push((node.kind, node.count));
        at = node.previous;
    }
    chain.reverse();
    let mut old_at = 0;
    let mut new_at = 0;
    let mut changes = Vec::new();
    for (kind, count) in chain {
        let text = if kind == Kind::Remove {
            let text = join(&old[old_at..old_at + count]);
            old_at += count;
            text
        } else {
            let text = join(&new[new_at..new_at + count]);
            new_at += count;
            if kind == Kind::Keep {
                old_at += count;
            }
            text
        };
        changes.push(Change { kind, text });
    }
    tidy(&mut changes, budget)?;
    Ok(changes)
}
fn leading(s: &str) -> &str {
    &s[..s.len() - s.trim_start_matches(space).len()]
}
fn trailing(s: &str) -> &str {
    &s[s.trim_end_matches(space).len()..]
}
fn prefix(a: &str, b: &str) -> String {
    a.chars()
        .zip(b.chars())
        .take_while(|(a, b)| a == b)
        .map(|(c, _)| c)
        .collect()
}
fn suffix(a: &str, b: &str) -> String {
    let mut chars = a
        .chars()
        .rev()
        .zip(b.chars().rev())
        .take_while(|(a, b)| a == b)
        .map(|(c, _)| c)
        .collect::<Vec<_>>();
    chars.reverse();
    chars.into_iter().collect()
}
fn replace_prefix(s: &mut String, old: &str, new: &str) -> Result<(), Limit> {
    let tail = s.strip_prefix(old).ok_or(Limit::Invariant)?;
    *s = format!("{new}{tail}");
    Ok(())
}
fn replace_suffix(s: &mut String, old: &str, new: &str) -> Result<(), Limit> {
    let head = s.strip_suffix(old).ok_or(Limit::Invariant)?;
    *s = format!("{head}{new}");
    Ok(())
}
fn overlap(a: &str, b: &str, budget: &mut Budget) -> Result<String, Limit> {
    budget.charge(a.len() + b.len())?;
    let pattern = b.chars().collect::<Vec<_>>();
    if pattern.is_empty() {
        return Ok(String::new());
    }
    let mut links = vec![0; pattern.len()];
    let mut length = 0;
    for i in 1..pattern.len() {
        while length > 0 && pattern[i] != pattern[length] {
            length = links[length - 1];
        }
        if pattern[i] == pattern[length] {
            length += 1;
        }
        links[i] = length;
    }
    length = 0;
    for c in a.chars() {
        while length > 0 && (length == pattern.len() || c != pattern[length]) {
            length = links[length - 1];
        }
        if c == pattern[length] {
            length += 1;
        }
    }
    Ok(pattern[..length].iter().collect())
}
fn tidy(changes: &mut [Change], budget: &mut Budget) -> Result<(), Limit> {
    let (mut start, mut deletion, mut insertion) = (None, None, None);
    for i in 0..=changes.len() {
        if i < changes.len() && changes[i].kind != Kind::Keep {
            if changes[i].kind == Kind::Remove {
                deletion = Some(i);
            } else {
                insertion = Some(i);
            }
            continue;
        }
        let end = (i < changes.len()).then_some(i);
        if insertion.is_some() || deletion.is_some() {
            dedupe(changes, start, deletion, insertion, end, budget)?;
        }
        start = end;
        deletion = None;
        insertion = None;
    }
    Ok(())
}
fn dedupe(
    c: &mut [Change],
    start: Option<usize>,
    deletion: Option<usize>,
    insertion: Option<usize>,
    end: Option<usize>,
    budget: &mut Budget,
) -> Result<(), Limit> {
    for at in [start, deletion, insertion, end].into_iter().flatten() {
        budget.charge(c[at].text.len())?;
    }
    if let (Some(d), Some(i)) = (deletion, insertion) {
        let (old_pre, old_post) = (
            leading(&c[d].text).to_owned(),
            trailing(&c[d].text).to_owned(),
        );
        let (new_pre, new_post) = (
            leading(&c[i].text).to_owned(),
            trailing(&c[i].text).to_owned(),
        );
        if let Some(s) = start {
            let common = prefix(&old_pre, &new_pre);
            replace_suffix(&mut c[s].text, &new_pre, &common)?;
            replace_prefix(&mut c[d].text, &common, "")?;
            replace_prefix(&mut c[i].text, &common, "")?;
        }
        if let Some(e) = end {
            let common = suffix(&old_post, &new_post);
            replace_prefix(&mut c[e].text, &new_post, &common)?;
            replace_suffix(&mut c[d].text, &common, "")?;
            replace_suffix(&mut c[i].text, &common, "")?;
        }
    } else if let Some(i) = insertion {
        if start.is_some() {
            let ws = leading(&c[i].text).len();
            c[i].text.drain(..ws);
        }
        if let Some(e) = end {
            let ws = leading(&c[e].text).len();
            c[e].text.drain(..ws);
        }
    } else if let Some(d) = deletion {
        match (start, end) {
            (Some(s), Some(e)) => {
                let full = leading(&c[e].text).to_owned();
                let pre = leading(&c[d].text).to_owned();
                let post = trailing(&c[d].text).to_owned();
                let first = prefix(&full, &pre);
                replace_prefix(&mut c[d].text, &first, "")?;
                let last = suffix(full.strip_prefix(&first).ok_or(Limit::Invariant)?, &post);
                replace_suffix(&mut c[d].text, &last, "")?;
                replace_prefix(&mut c[e].text, &full, &last)?;
                replace_suffix(&mut c[s].text, &full, &full[..full.len() - last.len()])?;
            }
            (None, Some(e)) => {
                let common = overlap(trailing(&c[d].text), leading(&c[e].text), budget)?;
                replace_suffix(&mut c[d].text, &common, "")?;
            }
            (Some(s), None) => {
                let common = overlap(trailing(&c[s].text), leading(&c[d].text), budget)?;
                replace_prefix(&mut c[d].text, &common, "")?;
            }
            (None, None) => {}
        }
    }
    Ok(())
}
