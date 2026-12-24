//! Conversations: review threads and the general stream.

use std::collections::HashSet;

use crate::model::{
    Ask, AskKind, Comment, Marks, Person, PullRequest, ReviewState, Thread, Timestamp, Viewer,
};

use crate::derive::people::{is_submitted, is_viewer_opt};
use crate::derive::{Context, excerpt_opt, new_ask};

#[derive(Debug, Clone)]
struct Entry {
    key: String,
    comment_id: Option<String>,
    author: Option<Person>,
    at: Timestamp,
    excerpt: String,
    mentions_you: bool,
    you_reacted: bool,
    url: String,
}

#[derive(Debug)]
pub(crate) struct ThreadAnalysis {
    pub ask: Option<Ask>,
    pub new_entry_keys: HashSet<String>,
}

#[derive(Debug)]
pub(crate) struct StreamAnalysis {
    pub ask: Option<Ask>,
    pub new_entry_keys: HashSet<String>,
}

#[derive(Debug, Clone, Copy)]
enum Resolved {
    Open,
    UpTo(Timestamp),
    All,
}

fn entry_from_comment(prefix: &str, comment: &Comment) -> Entry {
    Entry {
        key: format!("{prefix}:{}", comment.id),
        comment_id: Some(comment.id.clone()),
        author: comment.author.clone(),
        at: comment.at,
        excerpt: comment.excerpt.clone(),
        mentions_you: comment.mentions_you,
        you_reacted: comment.you_reacted,
        url: comment.url.clone(),
    }
}

fn thread_entries(thread: &Thread) -> Vec<Entry> {
    let prefix = format!("thread:{}", thread.id);
    thread
        .comments
        .iter()
        .map(|comment| entry_from_comment(&prefix, comment))
        .collect()
}

fn stream_entries(pr: &PullRequest) -> Vec<Entry> {
    let mut entries = Vec::new();
    if pr.description.mentions_you {
        entries.push(Entry {
            key: format!("stream:{}", pr.id),
            comment_id: None,
            author: pr.author.clone(),
            at: pr.opened_at,
            excerpt: pr.description.excerpt.clone(),
            mentions_you: true,
            you_reacted: pr.description.you_reacted,
            url: pr.url.clone(),
        });
    }
    for comment in &pr.comments {
        entries.push(entry_from_comment("stream", comment));
    }
    for review in &pr.reviews {
        let included = match review.state {
            ReviewState::Commented => !review.excerpt.is_empty(),
            ReviewState::Approved | ReviewState::ChangesRequested | ReviewState::Dismissed => {
                !review.excerpt.is_empty() && review.mentions_you
            }
            ReviewState::Unsubmitted => false,
        };
        if included {
            entries.push(Entry {
                key: format!("stream:{}", review.id),
                comment_id: Some(review.id.clone()),
                author: review.author.clone(),
                at: review.at,
                excerpt: review.excerpt.clone(),
                mentions_you: review.mentions_you,
                you_reacted: review.you_reacted,
                url: review.url.clone(),
            });
        }
    }
    entries.sort_by_key(|entry| entry.at);
    entries
}

fn handled_flags(
    entries: &[Entry],
    viewer: &Viewer,
    marks: &Marks,
    deliberate_at: Option<Timestamp>,
    resolved: Resolved,
) -> Vec<bool> {
    let mut handled = vec![false; entries.len()];
    let pivot = entries
        .iter()
        .enumerate()
        .fold(None, |last, (index, entry)| {
            let pivot = is_viewer_opt(&entry.author, viewer)
                || entry.you_reacted
                || marks.get(&entry.key).is_some_and(|mark| mark.done);
            if pivot { Some(index) } else { last }
        });
    if let Some(index) = pivot {
        handled[..=index].fill(true);
    }
    if let Some(time) = deliberate_at {
        for (index, entry) in entries.iter().enumerate() {
            if entry.at <= time {
                handled[index] = true;
            }
        }
    }
    match resolved {
        Resolved::Open => {}
        Resolved::UpTo(time) => {
            for (index, entry) in entries.iter().enumerate() {
                if entry.at <= time {
                    handled[index] = true;
                }
            }
        }
        Resolved::All => handled.fill(true),
    }
    handled
}

fn unhandled_flags(
    entries: &[Entry],
    viewer: &Viewer,
    marks: &Marks,
    deliberate_at: Option<Timestamp>,
    resolved: Resolved,
) -> Vec<bool> {
    let handled = handled_flags(entries, viewer, marks, deliberate_at, resolved);
    entries
        .iter()
        .enumerate()
        .map(|(index, entry)| !handled[index] && !is_viewer_opt(&entry.author, viewer))
        .collect()
}

fn seen_suffix(entries: &[Entry], marks: &Marks) -> Vec<bool> {
    let mut seen = vec![false; entries.len()];
    let mut any = false;
    for (index, entry) in entries.iter().enumerate().rev() {
        if marks.get(&entry.key).is_some_and(|mark| mark.seen) {
            any = true;
        }
        seen[index] = any;
    }
    seen
}

fn new_keys(
    entries: &[Entry],
    relevant: &[bool],
    marks: &Marks,
    ask: &Option<Ask>,
) -> HashSet<String> {
    let mut keys = HashSet::new();
    if !ask.as_ref().is_some_and(|ask| ask.is_new) {
        return keys;
    }
    let seen = seen_suffix(entries, marks);
    for (index, entry) in entries.iter().enumerate() {
        if relevant[index] && !seen[index] {
            keys.insert(entry.key.clone());
        }
    }
    keys
}

fn ask_from_entry(
    entry: &Entry,
    kind: AskKind,
    count: usize,
    context: &Context<'_>,
    marks: &Marks,
) -> Ask {
    let mut ask = new_ask(
        entry.key.clone(),
        kind,
        entry.at,
        entry.url.clone(),
        marks,
        context.signals,
    );
    ask.person = entry.author.clone();
    ask.comment = entry.comment_id.clone();
    ask.excerpt = excerpt_opt(&entry.excerpt);
    ask.count = count as i64;
    ask
}

pub(crate) fn analyse_thread(
    thread: &Thread,
    pr: &PullRequest,
    context: &Context<'_>,
    marks: &Marks,
    is_yours: bool,
    deliberate_at: Option<Timestamp>,
) -> ThreadAnalysis {
    let entries = thread_entries(thread);
    let resolved = if thread.is_resolved {
        match pr.observed.resolved.get(&thread.id) {
            Some(&time) => Resolved::UpTo(time),
            None => Resolved::All,
        }
    } else {
        Resolved::Open
    };
    let unhandled = unhandled_flags(&entries, context.viewer, marks, deliberate_at, resolved);
    let wrote_here = thread
        .comments
        .iter()
        .any(|comment| is_viewer_opt(&comment.author, context.viewer));
    let all_relevant = is_yours || wrote_here;
    let mut relevant = vec![false; entries.len()];
    for (index, entry) in entries.iter().enumerate() {
        relevant[index] = unhandled[index] && (all_relevant || entry.mentions_you);
    }
    let count = relevant.iter().filter(|&&value| value).count();
    let ask = relevant.iter().rposition(|&value| value).map(|last| {
        let entry = &entries[last];
        let kind = if entry.mentions_you {
            AskKind::Mention
        } else if wrote_here {
            AskKind::Reply
        } else {
            AskKind::Thread
        };
        let mut ask = ask_from_entry(entry, kind, count, context, marks);
        ask.thread = Some(thread.id.clone());
        ask.path = Some(thread.path.clone());
        ask.line = thread.line;
        ask
    });
    let new_entry_keys = new_keys(&entries, &relevant, marks, &ask);
    ThreadAnalysis {
        ask,
        new_entry_keys,
    }
}

fn is_bot(author: &Option<Person>) -> bool {
    author.as_ref().is_some_and(|person| person.is_bot)
}

fn last_participation_at(pr: &PullRequest, viewer: &Viewer) -> Option<Timestamp> {
    let mut latest: Option<Timestamp> = None;
    let mut consider = |at: Timestamp| {
        latest = Some(latest.map_or(at, |best| best.max(at)));
    };
    for thread in &pr.threads {
        for comment in &thread.comments {
            if is_viewer_opt(&comment.author, viewer) {
                consider(comment.at);
            }
        }
    }
    for comment in &pr.comments {
        if is_viewer_opt(&comment.author, viewer) {
            consider(comment.at);
        }
    }
    for review in &pr.reviews {
        if is_submitted(review) && is_viewer_opt(&review.author, viewer) {
            consider(review.at);
        }
    }
    latest
}

pub(crate) fn analyse_stream(
    pr: &PullRequest,
    context: &Context<'_>,
    marks: &Marks,
    is_yours: bool,
    taking_part: bool,
    deliberate_at: Option<Timestamp>,
) -> StreamAnalysis {
    let entries = stream_entries(pr);
    let unhandled = unhandled_flags(
        &entries,
        context.viewer,
        marks,
        deliberate_at,
        Resolved::Open,
    );
    let (relevant, ask) = if is_yours {
        yours_stream(&entries, &unhandled, context, marks)
    } else {
        theirs_stream(pr, &entries, &unhandled, context, marks, taking_part)
    };
    let new_entry_keys = new_keys(&entries, &relevant, marks, &ask);
    StreamAnalysis {
        ask,
        new_entry_keys,
    }
}

fn no_stream_ask(len: usize) -> (Vec<bool>, Option<Ask>) {
    (vec![false; len], None)
}

fn yours_stream(
    entries: &[Entry],
    unhandled: &[bool],
    context: &Context<'_>,
    marks: &Marks,
) -> (Vec<bool>, Option<Ask>) {
    let relevant: Vec<bool> = entries
        .iter()
        .enumerate()
        .map(|(index, entry)| unhandled[index] && (!is_bot(&entry.author) || entry.mentions_you))
        .collect();
    let count = relevant.iter().filter(|&&value| value).count();
    let ask = relevant.iter().rposition(|&value| value).map(|last| {
        let kind = if entries[last].mentions_you {
            AskKind::Mention
        } else {
            AskKind::Comment
        };
        ask_from_entry(&entries[last], kind, count, context, marks)
    });
    (relevant, ask)
}

fn theirs_stream(
    pr: &PullRequest,
    entries: &[Entry],
    unhandled: &[bool],
    context: &Context<'_>,
    marks: &Marks,
    taking_part: bool,
) -> (Vec<bool>, Option<Ask>) {
    if let Some(result) = mention_stream(entries, unhandled, context, marks) {
        return result;
    }
    if !taking_part {
        return no_stream_ask(entries.len());
    }
    let Some(participated_at) = last_participation_at(pr, context.viewer) else {
        return no_stream_ask(entries.len());
    };
    follow_up_stream(entries, unhandled, context, marks, participated_at)
}

fn mention_stream(
    entries: &[Entry],
    unhandled: &[bool],
    context: &Context<'_>,
    marks: &Marks,
) -> Option<(Vec<bool>, Option<Ask>)> {
    let mentions: Vec<usize> = entries
        .iter()
        .enumerate()
        .filter(|(index, entry)| unhandled[*index] && entry.mentions_you)
        .map(|(index, _)| index)
        .collect();
    if mentions.is_empty() {
        return None;
    }
    let mut relevant = vec![false; entries.len()];
    for &index in &mentions {
        relevant[index] = true;
    }
    let last = mentions[mentions.len() - 1];
    let ask = ask_from_entry(
        &entries[last],
        AskKind::Mention,
        mentions.len(),
        context,
        marks,
    );
    Some((relevant, Some(ask)))
}

fn follow_up_stream(
    entries: &[Entry],
    unhandled: &[bool],
    context: &Context<'_>,
    marks: &Marks,
    participated_at: Timestamp,
) -> (Vec<bool>, Option<Ask>) {
    let last_seen = entries
        .iter()
        .enumerate()
        .rev()
        .find(|(_, entry)| marks.get(&entry.key).is_some_and(|mark| mark.seen))
        .map(|(index, _)| index);
    let relevant: Vec<bool> = entries
        .iter()
        .enumerate()
        .map(|(index, entry)| {
            unhandled[index]
                && !is_bot(&entry.author)
                && entry.at > participated_at
                && last_seen.is_none_or(|seen| index > seen)
        })
        .collect();
    let count = relevant.iter().filter(|&&value| value).count();
    let ask = if count > 0 {
        relevant
            .iter()
            .rposition(|&value| value)
            .map(|last| ask_from_entry(&entries[last], AskKind::FollowUp, count, context, marks))
    } else {
        None
    };
    (relevant, ask)
}
