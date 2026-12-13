//! The established set E for one resumption point (Eval P counting
//! ground, prespecified in the lane record before any run):
//! the record's own path, every artefact path cited in the
//! pre-boundary text, and every backticked gate/check name the
//! pre-boundary text records. A resumption action that reads or
//! re-runs a member of E re-reads an already-established fact.

use crate::record::parse_record;
use std::collections::BTreeSet;

/// Maximum members kept in either component of E.
pub const ESTABLISHED_SET_MEMBERS_MAX: usize = 4096;

/// The established set for one resumption point.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EstablishedSet {
    /// The lane record's own path, as cited.
    pub record_path: String,
    /// Artefact paths cited pre-boundary.
    pub cited_paths: BTreeSet<String>,
    /// Backticked gate/check names recorded pre-boundary.
    pub gates: BTreeSet<String>,
}

fn is_path_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-' | '/' | '~' | '+')
}

/// Extract path-like tokens: runs of path characters that contain
/// a '/' and start at a path-ish anchor (~/ or /home/), plus any
/// backticked span containing '/'.
fn extract_paths(text: &str, out: &mut BTreeSet<String>) {
    let bytes = text.as_bytes();
    let mut idx = 0usize;
    while idx < bytes.len() {
        let anchored = text[idx..].starts_with("~/") || text[idx..].starts_with("/home/");
        if anchored {
            let mut end = idx;
            while end < text.len() && is_path_char(text[end..].chars().next().unwrap()) {
                end += text[end..].chars().next().unwrap().len_utf8();
            }
            let token = text[idx..end]
                .trim_end_matches(['.', ',', ';', ':'])
                .to_string();
            if token.contains('/') && out.len() < ESTABLISHED_SET_MEMBERS_MAX {
                out.insert(token);
            }
            idx = end;
        } else {
            idx += text[idx..].chars().next().map_or(1, |c| c.len_utf8());
        }
    }
    // Backticked spans containing a slash are cited paths too.
    for span in backticked_spans(text) {
        if span.contains('/') && !span.contains(' ') && out.len() < ESTABLISHED_SET_MEMBERS_MAX {
            out.insert(span.trim_end_matches(['.', ',', ';', ':']).to_string());
        }
    }
}

/// All backticked spans in `text`, bounded in count and length.
pub fn backticked_spans(text: &str) -> Vec<String> {
    let mut spans = Vec::new();
    let mut rest = text;
    while let Some(open) = rest.find('`') {
        let after = &rest[open + 1..];
        let Some(close) = after.find('`') else { break };
        let span = &after[..close];
        if !span.is_empty() && span.len() <= 80 && !span.contains('\n') {
            spans.push(span.to_string());
        }
        if spans.len() >= ESTABLISHED_SET_MEMBERS_MAX {
            break;
        }
        rest = &after[close + 1..];
    }
    spans
}

/// The pre-boundary text: everything before the first per-phase
/// section heading that references the first remaining phase. If
/// no such heading exists, the whole text (a conservative E: more
/// facts count as established, identically for both arms).
pub fn pre_boundary_text(text: &str, boundary_index: usize) -> String {
    let facts = parse_record(text, "");
    if boundary_index == 0 || boundary_index >= facts.phases.len() {
        return text.to_string();
    }
    let next_id = facts.phases[boundary_index].id;
    let mut offset = 0usize;
    for line in text.split('\n') {
        let is_head = line.starts_with("## ") || line.starts_with("### ");
        if is_head && crate::record::heading_references_phase(line, next_id) {
            return text[..offset].to_string();
        }
        offset += line.len() + 1;
    }
    text.to_string()
}

/// Build E for one resumption point.
pub fn established_set(text: &str, boundary_index: usize, record_path: &str) -> EstablishedSet {
    let pre = pre_boundary_text(text, boundary_index);
    let mut cited_paths = BTreeSet::new();
    extract_paths(&pre, &mut cited_paths);
    let mut gates = BTreeSet::new();
    for span in backticked_spans(&pre) {
        if span.len() >= 3 && !span.contains('/') && gates.len() < ESTABLISHED_SET_MEMBERS_MAX {
            gates.insert(span);
        }
    }
    EstablishedSet {
        record_path: record_path.to_string(),
        cited_paths,
        gates,
    }
}
