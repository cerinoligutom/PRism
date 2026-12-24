//! Everything the detail pane shows about one pull request.

use crate::model::{
    Bodies, CommentDetail, PullRequest, PullRequestDetail, ReviewState, Row, StreamEntry,
    StreamKind, ThreadDetail, ThreadState, Timestamp,
};

use crate::derive::people::is_submitted;
use crate::derive::row::Analysis;
use crate::derive::stats;

pub(crate) fn build(
    pr: &PullRequest,
    bodies: &Bodies,
    fetched_at: Timestamp,
    analysis: &Analysis,
    row: Row,
) -> PullRequestDetail {
    PullRequestDetail {
        row,
        description: bodies.description.clone(),
        threads: build_threads(pr, bodies, analysis),
        stream: build_stream(pr, bodies, analysis),
        checks: pr.checks.runs.clone(),
        events: pr.events.clone(),
        stats: stats::compute(pr),
        fetched_at,
    }
}

fn build_threads(pr: &PullRequest, bodies: &Bodies, analysis: &Analysis) -> Vec<ThreadDetail> {
    let mut threads: Vec<ThreadDetail> = pr
        .threads
        .iter()
        .zip(&analysis.threads)
        .map(|(thread, analysed)| {
            let state = if analysed.ask.is_some() {
                ThreadState::NeedsYou
            } else if thread.is_resolved {
                ThreadState::Resolved
            } else {
                ThreadState::Open
            };
            let comments = thread
                .comments
                .iter()
                .map(|comment| {
                    let key = format!("thread:{}:{}", thread.id, comment.id);
                    CommentDetail {
                        id: comment.id.clone(),
                        url: comment.url.clone(),
                        author: comment.author.clone(),
                        at: comment.at,
                        html: html_for(bodies, &comment.id, &comment.excerpt),
                        is_new: analysed.new_entry_keys.contains(&key),
                    }
                })
                .collect();
            ThreadDetail {
                id: thread.id.clone(),
                url: thread
                    .comments
                    .first()
                    .map(|comment| comment.url.clone())
                    .unwrap_or_default(),
                path: thread.path.clone(),
                line: thread.line,
                state,
                is_outdated: thread.is_outdated,
                resolved_by: thread.resolved_by.clone(),
                ask: analysed.ask.as_ref().map(|ask| ask.key.clone()),
                hunk: bodies.hunks.get(&thread.id).cloned().unwrap_or_default(),
                comments,
            }
        })
        .collect();
    threads.sort_by(|a, b| {
        thread_state_rank(a.state)
            .cmp(&thread_state_rank(b.state))
            .then_with(|| match a.state {
                ThreadState::Open => opened_at(a).cmp(&opened_at(b)),
                ThreadState::NeedsYou | ThreadState::Resolved => {
                    last_comment_at(b).cmp(&last_comment_at(a))
                }
            })
    });
    threads
}

fn thread_state_rank(state: ThreadState) -> u8 {
    match state {
        ThreadState::NeedsYou => 0,
        ThreadState::Open => 1,
        ThreadState::Resolved => 2,
    }
}

fn opened_at(thread: &ThreadDetail) -> Timestamp {
    thread
        .comments
        .first()
        .map(|comment| comment.at)
        .unwrap_or_default()
}

fn last_comment_at(thread: &ThreadDetail) -> Timestamp {
    thread
        .comments
        .last()
        .map(|comment| comment.at)
        .unwrap_or_default()
}

fn build_stream(pr: &PullRequest, bodies: &Bodies, analysis: &Analysis) -> Vec<StreamEntry> {
    let mut entries: Vec<(Timestamp, StreamEntry)> = Vec::new();
    for comment in &pr.comments {
        let key = format!("stream:{}", comment.id);
        entries.push((
            comment.at,
            StreamEntry {
                kind: StreamKind::Comment,
                review: None,
                comment: CommentDetail {
                    id: comment.id.clone(),
                    url: comment.url.clone(),
                    author: comment.author.clone(),
                    at: comment.at,
                    html: html_for(bodies, &comment.id, &comment.excerpt),
                    is_new: analysis.stream.new_entry_keys.contains(&key),
                },
            },
        ));
    }
    for review in &pr.reviews {
        if !is_submitted(review) {
            continue;
        }
        if review.state == ReviewState::Commented && review.excerpt.is_empty() {
            continue;
        }
        let key = format!("stream:{}", review.id);
        entries.push((
            review.at,
            StreamEntry {
                kind: StreamKind::Review,
                review: Some(review.state),
                comment: CommentDetail {
                    id: review.id.clone(),
                    url: review.url.clone(),
                    author: review.author.clone(),
                    at: review.at,
                    html: html_for(bodies, &review.id, &review.excerpt),
                    is_new: analysis.stream.new_entry_keys.contains(&key),
                },
            },
        ));
    }
    entries.sort_by_key(|entry| entry.0);
    entries.into_iter().map(|(_, entry)| entry).collect()
}

fn html_for(bodies: &Bodies, id: &str, excerpt: &str) -> String {
    bodies
        .comments
        .get(id)
        .cloned()
        .unwrap_or_else(|| escape_html(excerpt))
}

fn escape_html(text: &str) -> String {
    let mut escaped = String::with_capacity(text.len());
    for character in text.chars() {
        match character {
            '&' => escaped.push_str("&amp;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            '"' => escaped.push_str("&quot;"),
            _ => escaped.push(character),
        }
    }
    escaped
}
