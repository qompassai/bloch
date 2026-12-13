//! Part A serializers (DESIGN.md §4): the flat control layout and
//! the state-grouped layout over ONE parsed fact set.
//!
//! Fact identity is the invariant: both serializers consume the
//! same `BoundaryFacts`; only order, label placement and grouping
//! differ (the paper's confound, accepted as a bundle — DESIGN.md
//! §4 A1). Counts are retained in both layouts (the paper's count
//! layout is the control, not the enemy).

use crate::record::RecordFacts;
use crate::taxonomy::PresentationState;
use std::collections::BTreeMap;

/// One retained item at a resumption boundary: a phase, its
/// presentation state, and its recorded outcome evidence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BoundaryItem {
    /// Phase number as written.
    pub phase_id: u32,
    /// Phase name from the phase list.
    pub name: String,
    /// Presentation state at the boundary.
    pub state: PresentationState,
    /// Recorded outcome lines (established phases only).
    pub outcome_lines: Vec<String>,
}

/// The retained fact set at a phase boundary: the lane's phases,
/// split at `boundary_index` (phases before it are established;
/// phases from it on are not started).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BoundaryFacts {
    /// Lane title (record title).
    pub title: String,
    /// One-line statement of the lane's commission, from the record.
    pub commission_line: String,
    /// Items in phase order.
    pub items: Vec<BoundaryItem>,
    /// Name of the next phase to begin, if any remains.
    pub next_phase: Option<String>,
}

/// Build the boundary fact set from parsed facts.
///
/// Contract: `boundary_index` is a count of established phases,
/// clamped into `0..=phases.len()` by checked construction at the
/// call site; established phases carry their outcome lines,
/// remaining phases carry none.
pub fn boundary_facts(facts: &RecordFacts, boundary_index: usize) -> BoundaryFacts {
    assert!(boundary_index <= facts.phases.len());
    let items: Vec<BoundaryItem> = facts
        .phases
        .iter()
        .enumerate()
        .map(|(idx, phase)| BoundaryItem {
            phase_id: phase.id,
            name: phase.name.clone(),
            state: if idx < boundary_index {
                PresentationState::DoneVerified
            } else {
                PresentationState::NotStarted
            },
            outcome_lines: if idx < boundary_index {
                phase.outcome_lines.clone()
            } else {
                Vec::new()
            },
        })
        .collect();
    let next_phase = facts
        .phases
        .get(boundary_index)
        .map(|phase| format!("P{} — {}", phase.id, phase.name));
    BoundaryFacts {
        title: facts.title.clone(),
        commission_line: commission_line(facts),
        items,
        next_phase,
    }
}

/// The lane identity line both layouts carry in their header:
/// origin lane + record title. Identical in both arms by
/// construction — it is context, not a measured fact.
fn commission_line(facts: &RecordFacts) -> String {
    format!("{} — {}", facts.origin_lane, facts.title)
}

fn counts_by_state(facts: &BoundaryFacts) -> BTreeMap<PresentationState, usize> {
    let mut counts: BTreeMap<PresentationState, usize> = BTreeMap::new();
    for item in &facts.items {
        *counts.entry(item.state).or_insert(0) += 1;
    }
    counts
}

fn counts_line(facts: &BoundaryFacts) -> String {
    let counts = counts_by_state(facts);
    let parts: Vec<String> = PresentationState::ALL
        .iter()
        .filter_map(|state| {
            counts
                .get(state)
                .map(|count| format!("{}: {}", state.heading(), count))
        })
        .collect();
    format!("counts — {}", parts.join(", "))
}

fn item_line(item: &BoundaryItem) -> String {
    format!(
        "- [{}] P{} — {}",
        item.state.heading(),
        item.phase_id,
        item.name
    )
}

fn push_item(out: &mut String, item: &BoundaryItem) {
    out.push_str(&item_line(item));
    out.push('\n');
    for line in &item.outcome_lines {
        out.push_str("  - ");
        out.push_str(line);
        out.push('\n');
    }
}

/// The flat control layout: items in phase order, each with its
/// own state label, counts retained (DESIGN.md §4: the paper's
/// count layout is the control).
pub fn serialize_flat(facts: &BoundaryFacts) -> String {
    let mut out = String::new();
    out.push_str("# Retained memory — flat layout\n\n");
    out.push_str(&format!("lane: {}\n", facts.commission_line));
    out.push_str(&format!("{}\n\n", counts_line(facts)));
    for item in &facts.items {
        push_item(&mut out, item);
    }
    out
}

/// The state-grouped layout: identical facts under state headings,
/// per-group counts retained, and a progress block naming the next
/// action per group (DESIGN.md §4 A1).
pub fn serialize_grouped(facts: &BoundaryFacts) -> String {
    let counts = counts_by_state(facts);
    let mut out = String::new();
    out.push_str("# Retained memory — state-grouped layout\n\n");
    out.push_str(&format!("lane: {}\n\n", facts.commission_line));
    for state in PresentationState::ALL {
        let Some(count) = counts.get(&state) else {
            continue;
        };
        out.push_str(&format!("## {} ({})\n\n", state.heading(), count));
        for item in facts.items.iter().filter(|item| item.state == state) {
            push_item(&mut out, item);
        }
        out.push('\n');
    }
    out.push_str("## progress\n\n");
    match &facts.next_phase {
        Some(next) => out.push_str(&format!("- next action: begin {next}\n")),
        None => out.push_str("- next action: none — all phases established\n"),
    }
    if let Some(count) = counts.get(&PresentationState::DoneVerified) {
        out.push_str(&format!(
            "- established: {count} phase(s) done / verified; their outcome lines ride above\n"
        ));
    }
    out
}

/// The multiset of item lines a serialization carries — the
/// fact-identity check parses both layouts back to this.
pub fn item_lines_of(serialized: &str) -> Vec<String> {
    let mut items: Vec<String> = serialized
        .lines()
        .filter(|line| line.starts_with("- ["))
        .map(str::to_string)
        .collect();
    items.sort();
    items
}
