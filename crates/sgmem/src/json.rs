//! Minimal deterministic JSON emission (std-only; sorted keys and
//! members everywhere, so two runs over the same corpus produce
//! byte-identical output — the determinism control compares bytes).

use crate::established::EstablishedSet;
use crate::group::{Grouping, Signature};

/// Escape a string for JSON output.
pub fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

fn quoted(text: &str) -> String {
    format!("\"{}\"", escape(text))
}

fn string_array(items: &[String]) -> String {
    let parts: Vec<String> = items.iter().map(|item| quoted(item)).collect();
    format!("[{}]", parts.join(", "))
}

/// One signature as a JSON object (keys in field order).
pub fn signature_json(signature: &Signature) -> String {
    let prov: Vec<String> = signature
        .field_provenance
        .iter()
        .map(|prov| quoted(prov.name()))
        .collect();
    format!(
        "{{\"record\": {}, \"task_class\": {}, \"phase_profile\": {}, \
         \"phase_reached\": {}, \"outcome_class\": {}, \"seal_sha\": {}, \
         \"broker_class\": {}, \"origin_lane\": {}, \"content_label\": {}, \
         \"field_provenance\": [{}]}}",
        quoted(&signature.record_name),
        quoted(signature.task_class.name()),
        string_array(&signature.phase_profile),
        signature
            .phase_reached
            .as_deref()
            .map_or_else(|| "null".to_string(), quoted),
        signature
            .outcome_class
            .map_or_else(|| "null".to_string(), |class| quoted(class.token())),
        signature
            .seal_sha
            .as_deref()
            .map_or_else(|| "null".to_string(), quoted),
        quoted(signature.broker_class.name()),
        quoted(&signature.origin_lane),
        signature
            .content_label
            .as_deref()
            .map_or_else(|| "null".to_string(), quoted),
        prov.join(", "),
    )
}

/// A whole grouping as deterministic JSON: groups sorted by key
/// (BTreeMap order), members in corpus order, quarantine in corpus
/// order.
pub fn grouping_json(grouping: &Grouping) -> String {
    let mut group_parts: Vec<String> = Vec::new();
    for ((task_class, outcome), members) in &grouping.groups {
        group_parts.push(format!(
            "{}: {}",
            quoted(&format!("{}|{}", task_class.name(), outcome.token())),
            string_array(members),
        ));
    }
    let mut quarantine_parts: Vec<String> = Vec::new();
    for (name, reason) in &grouping.quarantine {
        quarantine_parts.push(format!(
            "{{\"record\": {}, \"reason\": {}}}",
            quoted(name),
            quoted(&reason.describe()),
        ));
    }
    format!(
        "{{\"groups\": {{{}}}, \"quarantine\": [{}]}}",
        group_parts.join(", "),
        quarantine_parts.join(", "),
    )
}

/// An established set as deterministic JSON.
pub fn established_json(set: &EstablishedSet) -> String {
    let paths: Vec<String> = set.cited_paths.iter().cloned().collect();
    let gates: Vec<String> = set.gates.iter().cloned().collect();
    format!(
        "{{\"record\": {}, \"cited_paths\": {}, \"gates\": {}}}",
        quoted(&set.record_path),
        string_array(&paths),
        string_array(&gates),
    )
}
