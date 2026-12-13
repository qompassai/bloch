//! Battery for the sgmem grouping core.
//! Validation half (v_*): the design's invariants hold on known
//! fixtures. Adversarial half (a_*): the failure shapes the design
//! names — out-of-taxonomy states, missing outcomes, wrong-state
//! exclusion, empty and duplicate corpora — behave as specified.

use sgmem::established::established_set;
use sgmem::group::{Grouping, derive_signature, group_signatures, query_group};
use sgmem::json::grouping_json;
use sgmem::present::{boundary_facts, item_lines_of, serialize_flat, serialize_grouped};
use sgmem::record::{BrokerClass, OutcomeParse, parse_record};
use sgmem::taxonomy::{OutcomeClass, PresentationState, Provenance, TaskClass};

const SEAL_A: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

fn fixture(title: &str, verdict_line: &str) -> String {
    format!(
        "# {title}\n\n## Commission\n\nCommission text.\n\n## Phase list\n\n\
         - P0 — Skeleton: record created.\n\
         - P1 — Build: the work.\n\
         - P2 — Gate: the battery.\n\
         - P3 — Close: final seal.\n\n\
         ## P0 — Skeleton (complete)\n\n- Skeleton created and sealed. PASS\n\n\
         ## P1 — Build (complete)\n\n- Build finished rc=0.\n\n\
         ## P2 — Gate (complete)\n\n- Battery green, counts recorded.\n\n\
         {verdict_line}\n\n<!-- record-seal/1 sha256={SEAL_A} -->\n"
    )
}

fn landed(title: &str) -> String {
    fixture(title, "## Verdict — LANDED\n\nThe lane ends LANDED.")
}

fn group_of(texts: &[(&str, &str)]) -> Grouping {
    let items: Vec<_> = texts
        .iter()
        .map(|(name, text)| {
            let facts = parse_record(text, "lane-x");
            let outcome = facts.outcome.clone();
            (derive_signature(name, &facts), outcome)
        })
        .collect();
    group_signatures(&items)
}

// ---------- validation ----------

#[test]
fn v_parse_fixture_signature() {
    let facts = parse_record(&landed("Alpha landing record"), "alpha-lane");
    assert_eq!(facts.phases.len(), 4);
    assert_eq!(
        facts.outcome,
        OutcomeParse::Classified(OutcomeClass::Landed)
    );
    assert_eq!(facts.task_class, TaskClass::LandingPush);
    assert_eq!(facts.seal_sha.as_deref(), Some(SEAL_A));
    let signature = derive_signature("alpha.md", &facts);
    assert_eq!(
        signature.phase_reached.as_deref(),
        Some(facts.phases[3].name.as_str())
    );
    assert_eq!(signature.field_provenance[3], Provenance::Recorded);
}

#[test]
fn v_group_query_returns_exactly_the_group() {
    let alpha = landed("Alpha landing record");
    let beta = landed("Beta landing record");
    let gamma = fixture("Gamma extraction record", "## Verdict — COMPLETE");
    let delta = fixture("Delta design record", "## Verdict — FAIL");
    let grouping = group_of(&[
        ("alpha.md", &alpha),
        ("beta.md", &beta),
        ("gamma.md", &gamma),
        ("delta.md", &delta),
    ]);
    // Independent census: scan the fixtures' expected keys by hand.
    let expected: Vec<&str> = vec!["alpha.md", "beta.md"];
    let got = query_group(&grouping, (TaskClass::LandingPush, OutcomeClass::Landed));
    assert_eq!(got, expected);
    assert_eq!(
        query_group(&grouping, (TaskClass::ExtractionRe, OutcomeClass::Complete)),
        vec!["gamma.md"]
    );
    assert!(grouping.quarantine.is_empty());
}

#[test]
fn v_serializers_carry_identical_facts() {
    let facts = parse_record(&landed("Alpha landing record"), "alpha-lane");
    let boundary = boundary_facts(&facts, 2);
    let flat = serialize_flat(&boundary);
    let grouped = serialize_grouped(&boundary);
    assert_eq!(item_lines_of(&flat), item_lines_of(&grouped));
    assert!(flat.contains("counts — done / verified: 2, not-started: 2"));
    assert!(grouped.contains("## done / verified (2)"));
    assert!(grouped.contains("## not-started (2)"));
    assert!(grouped.contains("next action: begin P2"));
}

#[test]
fn v_boundary_states_and_evidence() {
    let facts = parse_record(&landed("Alpha landing record"), "alpha-lane");
    let boundary = boundary_facts(&facts, 2);
    assert_eq!(boundary.items[0].state, PresentationState::DoneVerified);
    assert!(!boundary.items[0].outcome_lines.is_empty());
    assert_eq!(boundary.items[3].state, PresentationState::NotStarted);
    assert!(boundary.items[3].outcome_lines.is_empty());
    let at_start = boundary_facts(&facts, 0);
    assert!(
        at_start
            .items
            .iter()
            .all(|item| item.state == PresentationState::NotStarted)
    );
    let at_end = boundary_facts(&facts, 4);
    assert!(at_end.next_phase.is_none());
}

#[test]
fn v_grouping_is_byte_deterministic() {
    let alpha = landed("Alpha landing record");
    let gamma = fixture("Gamma extraction record", "## Verdict — COMPLETE");
    let first = grouping_json(&group_of(&[("alpha.md", &alpha), ("gamma.md", &gamma)]));
    let second = grouping_json(&group_of(&[("alpha.md", &alpha), ("gamma.md", &gamma)]));
    assert_eq!(first, second);
}

#[test]
fn v_established_set_stops_at_the_boundary() {
    let text = "# Lane record\n\n## Commission\n\nUses `some_gate_check` and \
                ~/workspace/some-lane/artefact.md here.\n\n## Phase list\n\n\
                - P0 — Skeleton: record created.\n\
                - P1 — Build: the work.\n\
                - P2 — Gate: the battery.\n\
                - P3 — Close: final seal.\n\n\
                ## P0 — Skeleton (complete)\n\n- Done.\n\n\
                ## P1 — Build (complete)\n\n- Done.\n\n\
                ## P2 — Gate (complete)\n\n- Later cites ~/workspace/post-boundary/secret.md\n";
    let set = established_set(text, 2, "~/workspace/lane/RECORD.md");
    assert!(
        set.cited_paths
            .contains("~/workspace/some-lane/artefact.md")
    );
    assert!(
        !set.cited_paths
            .contains("~/workspace/post-boundary/secret.md")
    );
    assert!(set.gates.contains("some_gate_check"));
}

#[test]
fn v_signature_size_is_pinned() {
    // Struct-in-collection discipline: silent growth fails here.
    assert!(std::mem::size_of::<sgmem::group::Signature>() <= 512);
}

// ---------- adversarial ----------

#[test]
fn a_out_of_taxonomy_outcome_is_quarantined() {
    let text = fixture("Zeta landing record", "## Outcome: WOBBLED\n\nIt wobbled.");
    let facts = parse_record(&text, "zeta-lane");
    assert_eq!(
        facts.outcome,
        OutcomeParse::OutOfTaxonomy("WOBBLED".to_string())
    );
    let grouping = group_of(&[("zeta.md", &text)]);
    assert!(grouping.groups.is_empty());
    assert_eq!(grouping.quarantine.len(), 1);
    assert_eq!(
        grouping.quarantine[0].1.describe(),
        "outcome-out-of-taxonomy:WOBBLED"
    );
}

#[test]
fn a_missing_outcome_is_quarantined_not_defaulted() {
    let text = "# Eta quiet record\n\n## Commission\n\nQuiet work.\n\n## Phase list\n\n\
                - P0 — Skeleton: record created.\n\
                - P1 — Build: the work.\n\
                - P2 — Gate: the battery.\n\
                - P3 — Close: final seal.\n\n\
                ## P0 — Skeleton (done)\n\n- Skeleton created and put away.\n";
    let facts = parse_record(text, "eta-lane");
    assert_eq!(facts.outcome, OutcomeParse::Missing);
    let grouping = group_of(&[("eta.md", text)]);
    assert!(grouping.groups.is_empty());
    assert_eq!(grouping.quarantine[0].1.describe(), "outcome-missing");
}

#[test]
fn a_wrong_state_record_is_not_returned_via_the_state_path() {
    // The design §8 must-fail shape: a record whose signature is
    // deliberately misassigned must not surface for the state the
    // query seeks.
    let misassigned = fixture(
        "Echo landing record",
        "## Verdict — FAIL\n\nIt did not land.",
    );
    let grouping = group_of(&[("echo.md", &misassigned)]);
    assert!(query_group(&grouping, (TaskClass::LandingPush, OutcomeClass::Landed)).is_empty());
    assert_eq!(
        query_group(&grouping, (TaskClass::LandingPush, OutcomeClass::Fail)),
        vec!["echo.md"]
    );
}

#[test]
fn a_empty_corpus_groups_to_empty() {
    let grouping = group_signatures(&[]);
    assert!(grouping.groups.is_empty());
    assert!(grouping.quarantine.is_empty());
    assert_eq!(
        grouping_json(&grouping),
        "{\"groups\": {}, \"quarantine\": []}"
    );
}

#[test]
fn a_duplicate_records_are_both_filed_in_order() {
    let alpha = landed("Alpha landing record");
    let grouping = group_of(&[("alpha-copy-1.md", &alpha), ("alpha-copy-2.md", &alpha)]);
    assert_eq!(
        query_group(&grouping, (TaskClass::LandingPush, OutcomeClass::Landed)),
        vec!["alpha-copy-1.md", "alpha-copy-2.md"]
    );
}

#[test]
fn a_unicode_window_around_broker_does_not_panic() {
    // Regression: the broker-class window is a fixed byte width;
    // multi-byte characters ('—' is 3 bytes) inside it must not
    // panic the deriver on real-world record text.
    let dashes = "—".repeat(25);
    let text = format!(
        "# Zeta record\n\n## Phase list\n\n- P0 — Only phase: x.\n\n## P0 — Only phase\n\n- Done.\n\n{dashes} broker cpu class ran it.\n\n<!-- record-seal/1 sha256={} -->\n",
        "a".repeat(64)
    );
    let facts = parse_record(&text, "zeta-lane");
    assert_eq!(facts.broker_class, BrokerClass::Cpu);
}

#[test]
fn a_unlabelled_item_is_still_presented_with_missing_provenance() {
    let facts = parse_record(&landed("Alpha landing record"), "alpha-lane");
    assert!(facts.content_label.is_none());
    let signature = derive_signature("alpha.md", &facts);
    assert_eq!(signature.field_provenance[6], Provenance::Missing);
    let boundary = boundary_facts(&facts, 2);
    let grouped = serialize_grouped(&boundary);
    // Nothing is dropped for want of a label: all 4 items present.
    assert_eq!(item_lines_of(&grouped).len(), 4);
}
