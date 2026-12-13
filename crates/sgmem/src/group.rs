//! State signatures and grouping (DESIGN.md §5.1 shape, exercised
//! at Phase 1 scale as the battery / Eval P ground).
//!
//! Grouping is deterministic: groups key on (task_class,
//! outcome_class); members keep corpus order (which is filename
//! order at the CLI); anything the deriver could not classify into
//! the closed taxonomy is quarantined with a reason, never silently
//! grouped (DESIGN.md §5.4: derivation is recomputable, absence is
//! stated, and a misfiled item must remain visible as misfiled).

use crate::record::{BrokerClass, OutcomeParse, RecordFacts};
use crate::taxonomy::{OutcomeClass, Provenance, TaskClass};
use std::collections::BTreeMap;

/// One record's state signature (DESIGN.md §5.1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Signature {
    /// Corpus name of the record (its file name).
    pub record_name: String,
    /// Field #1.
    pub task_class: TaskClass,
    /// Field #2: phase names in order.
    pub phase_profile: Vec<String>,
    /// Field #2: the last phase the record lists.
    pub phase_reached: Option<String>,
    /// Field #4, when classified.
    pub outcome_class: Option<OutcomeClass>,
    /// Field #5: seal sha when the record carries one.
    pub seal_sha: Option<String>,
    /// Field #6.
    pub broker_class: BrokerClass,
    /// Field #10.
    pub origin_lane: String,
    /// Field #11, when the record states one.
    pub content_label: Option<String>,
    /// Per-field provenance, in field order
    /// (task_class, phase_profile, outcome, integrity, broker,
    /// origin_lane, content_label).
    pub field_provenance: [Provenance; 7],
}

/// Derive a signature from parsed facts.
pub fn derive_signature(record_name: &str, facts: &RecordFacts) -> Signature {
    let outcome_class = match &facts.outcome {
        OutcomeParse::Classified(class) => Some(*class),
        _ => None,
    };
    let outcome_prov = match &facts.outcome {
        OutcomeParse::Classified(_) => Provenance::Derived,
        _ => Provenance::Missing,
    };
    Signature {
        record_name: record_name.to_string(),
        task_class: facts.task_class,
        phase_profile: facts
            .phases
            .iter()
            .map(|phase| phase.name.clone())
            .collect(),
        phase_reached: facts.phases.last().map(|phase| phase.name.clone()),
        outcome_class,
        seal_sha: facts.seal_sha.clone(),
        broker_class: facts.broker_class,
        origin_lane: facts.origin_lane.clone(),
        content_label: facts.content_label.clone(),
        field_provenance: [
            Provenance::Derived,
            Provenance::Derived,
            outcome_prov,
            if facts.seal_sha.is_some() {
                Provenance::Recorded
            } else {
                Provenance::Missing
            },
            if facts.broker_class == BrokerClass::None {
                Provenance::Missing
            } else {
                Provenance::Derived
            },
            Provenance::Recorded,
            if facts.content_label.is_some() {
                Provenance::Recorded
            } else {
                Provenance::Missing
            },
        ],
    }
}

/// Why a record was quarantined instead of grouped.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum QuarantineReason {
    /// No outcome token found by the derivation rules.
    OutcomeMissing,
    /// A verdict-shaped line named a state outside the taxonomy.
    OutcomeOutOfTaxonomy(String),
}

impl QuarantineReason {
    /// Human-readable form for JSON and reports.
    pub fn describe(&self) -> String {
        match self {
            QuarantineReason::OutcomeMissing => "outcome-missing".to_string(),
            QuarantineReason::OutcomeOutOfTaxonomy(word) => {
                format!("outcome-out-of-taxonomy:{word}")
            }
        }
    }
}

/// A grouping key: (task_class, outcome_class).
pub type GroupKey = (TaskClass, OutcomeClass);

/// The result of grouping a corpus.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Grouping {
    /// Groups in deterministic (sorted-key) order; members in
    /// corpus order.
    pub groups: BTreeMap<GroupKey, Vec<String>>,
    /// Quarantined records with reasons, in corpus order.
    pub quarantine: Vec<(String, QuarantineReason)>,
}

/// Group signatures by (task_class, outcome_class).
///
/// Contract: total and deterministic. A signature with no outcome
/// class is quarantined with the reason its facts carry; it appears
/// in no group.
pub fn group_signatures(items: &[(Signature, OutcomeParse)]) -> Grouping {
    let mut groups: BTreeMap<GroupKey, Vec<String>> = BTreeMap::new();
    let mut quarantine: Vec<(String, QuarantineReason)> = Vec::new();
    for (signature, outcome_parse) in items {
        match (signature.outcome_class, outcome_parse) {
            (Some(class), _) => {
                groups
                    .entry((signature.task_class, class))
                    .or_default()
                    .push(signature.record_name.clone());
            }
            (None, OutcomeParse::OutOfTaxonomy(word)) => {
                quarantine.push((
                    signature.record_name.clone(),
                    QuarantineReason::OutcomeOutOfTaxonomy(word.clone()),
                ));
            }
            (None, _) => {
                quarantine.push((
                    signature.record_name.clone(),
                    QuarantineReason::OutcomeMissing,
                ));
            }
        }
    }
    Grouping { groups, quarantine }
}

/// The exact membership of one group (the state-path query).
/// Returns an empty vec for an unpopulated key — an empty group is
/// a stated result, not an error.
pub fn query_group<'a>(grouping: &'a Grouping, key: GroupKey) -> Vec<&'a str> {
    match grouping.groups.get(&key) {
        Some(members) => members.iter().map(String::as_str).collect(),
        None => Vec::new(),
    }
}
