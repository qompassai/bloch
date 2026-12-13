//! Lane-record parsing: the deriver's half of the design.
//!
//! Everything here is derivation over record text (DESIGN.md §3:
//! corpus fields are RECORDED, DERIVABLE, or MISSING — never
//! invented). The rules are deterministic and stated in code so the
//! audit can replay them exactly.

use crate::taxonomy::{OutcomeClass, TaskClass};

/// Maximum lines of outcome evidence carried per phase into a
/// retained summary.
pub const OUTCOME_LINES_PER_PHASE_MAX: usize = 3;
/// Maximum characters kept from any single outcome line.
pub const OUTCOME_LINE_CHARS_MAX: usize = 160;
/// Maximum characters kept from a phase-list item's name text.
pub const PHASE_NAME_CHARS_MAX: usize = 90;

/// How outcome derivation ended for a record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OutcomeParse {
    /// A token from the closed outcome taxonomy was found.
    Classified(OutcomeClass),
    /// No outcome token anywhere the rules look.
    Missing,
    /// A verdict-shaped line named a state outside the taxonomy.
    /// Carries the offending word. Never silently grouped.
    OutOfTaxonomy(String),
}

/// Broker class as narrated in a record (DESIGN.md §3.1, field #6).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BrokerClass {
    Cpu,
    Gpu,
    Unknown,
    None,
}

impl BrokerClass {
    /// The wire name used in JSON.
    pub fn name(self) -> &'static str {
        match self {
            BrokerClass::Cpu => "cpu",
            BrokerClass::Gpu => "gpu",
            BrokerClass::Unknown => "unknown",
            BrokerClass::None => "none",
        }
    }
}

/// One phase of a lane, as parsed from its record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PhaseFact {
    /// The phase number as written (P0, P1, ...).
    pub id: u32,
    /// The phase's name text from the phase list.
    pub name: String,
    /// Verdict-bearing lines from the phase's own sections.
    pub outcome_lines: Vec<String>,
}

/// The facts the deriver extracts from one record's text.
#[derive(Debug, Clone)]
pub struct RecordFacts {
    /// First `# ` heading line, without the marker.
    pub title: String,
    /// Directory the record lives in (its lane of origin).
    pub origin_lane: String,
    /// Seal sha256 from the record's seal line, if present.
    pub seal_sha: Option<String>,
    /// Phases in phase-list order.
    pub phases: Vec<PhaseFact>,
    /// Outcome derivation result.
    pub outcome: OutcomeParse,
    /// Task-class derivation result.
    pub task_class: TaskClass,
    /// Whether the task class came from the title (stronger) or the
    /// commission text (weaker); both are derivation.
    pub task_class_from_title: bool,
    /// Broker class as narrated.
    pub broker_class: BrokerClass,
    /// Content label if the record states one.
    pub content_label: Option<String>,
}

fn is_heading(line: &str) -> bool {
    line.starts_with("## ") || line.starts_with("### ")
}

fn heading_text(line: &str) -> &str {
    line.trim_start_matches('#').trim()
}

/// True when `word` occurs in `text` as a whole word (bounded by
/// non-alphanumeric, non-dash characters or string edges).
fn contains_word(text: &str, word: &str) -> bool {
    text.split(|c: char| !(c.is_ascii_alphanumeric() || c == '-'))
        .any(|part| part == word)
}

/// Split a line into whole words (alphanumeric + dash runs).
fn words(line: &str) -> Vec<&str> {
    line.split(|c: char| !(c.is_ascii_alphanumeric() || c == '-'))
        .filter(|part| !part.is_empty())
        .collect()
}

/// Parse the phase-list item that starts a line, if it is one.
/// Accepts `- P1 — name`, `- P1: name`, `- P1 Study: name`,
/// `- Phase 1 — name`.
fn phase_list_item(line: &str) -> Option<(u32, String)> {
    let trimmed = line.trim_start();
    let after_bullet = trimmed
        .strip_prefix("- ")
        .or_else(|| trimmed.strip_prefix("* "))?;
    let after_bullet = after_bullet.trim_start();
    let (digits, rest) = if let Some(tail) = after_bullet.strip_prefix("Phase ") {
        let digits: String = tail.chars().take_while(|c| c.is_ascii_digit()).collect();
        let digits_len = digits.len();
        (digits, &tail[digits_len..])
    } else if after_bullet.starts_with('P') {
        let digits: String = after_bullet[1..]
            .chars()
            .take_while(|c| c.is_ascii_digit())
            .collect();
        if digits.is_empty() {
            return None;
        }
        let digits_len = digits.len();
        (digits, &after_bullet[1 + digits_len..])
    } else {
        return None;
    };
    let id: u32 = digits.parse().ok()?;
    let name = rest
        .trim_start_matches([' ', '—', '–', ':', '-'])
        .trim()
        .chars()
        .take(PHASE_NAME_CHARS_MAX)
        .collect();
    Some((id, name))
}

fn is_phase_list_heading(heading: &str) -> bool {
    let low = heading.to_lowercase();
    low.contains("phase list") || low == "phases" || low.contains("phase plan")
}

/// Collect the phase list: items under a phase-list heading, with
/// wrapped continuation lines folded into the current item.
fn parse_phases(lines: &[&str]) -> Vec<(u32, String)> {
    let mut phases: Vec<(u32, String)> = Vec::new();
    let mut in_list = false;
    for line in lines {
        if is_heading(line) {
            in_list = is_phase_list_heading(heading_text(line));
            continue;
        }
        if !in_list {
            continue;
        }
        if let Some((id, name)) = phase_list_item(line) {
            phases.push((id, name));
        } else if line.starts_with(char::is_whitespace) && !line.trim().is_empty() {
            if let Some(last) = phases.last_mut() {
                if last.1.chars().count() < PHASE_NAME_CHARS_MAX {
                    last.1.push(' ');
                    last.1
                        .extend(line.trim().chars().take(PHASE_NAME_CHARS_MAX));
                    last.1 = last.1.chars().take(PHASE_NAME_CHARS_MAX).collect();
                }
            }
        }
    }
    phases
}

/// Section spans: (heading, start_line, end_line) over `lines`.
fn section_spans(lines: &[&str]) -> Vec<(String, usize, usize)> {
    let mut spans = Vec::new();
    let mut current: Option<(String, usize)> = None;
    for (idx, line) in lines.iter().enumerate() {
        if is_heading(line) {
            if let Some((head, start)) = current.take() {
                spans.push((head, start, idx));
            }
            current = Some((heading_text(line).to_string(), idx));
        }
    }
    if let Some((head, start)) = current {
        spans.push((head, start, lines.len()));
    }
    spans
}

/// True when a heading names phase `id` (as `P<id>` or `Phase <id>`).
pub fn heading_references_phase(heading: &str, id: u32) -> bool {
    let p_form = format!("P{id}");
    let phase_form = format!("Phase {id}");
    contains_word(heading, &p_form) || heading.contains(&phase_form)
}

const VERDICT_MARKERS: [&str; 10] = [
    "PASS", "FAIL", "COMPLETE", "complete", "AGREE", "DISAGREE", "rc=0", "sealed", "PRESENT",
    "HELD",
];

/// Outcome evidence lines for one phase, from its own sections.
fn phase_outcome_lines(lines: &[&str], spans: &[(String, usize, usize)], id: u32) -> Vec<String> {
    let mut marked: Vec<String> = Vec::new();
    let mut plain: Vec<String> = Vec::new();
    for (head, start, end) in spans {
        if !heading_references_phase(head, id) {
            continue;
        }
        for line in &lines[*start + 1..*end] {
            let trimmed = line.trim();
            if trimmed.is_empty() || trimmed.starts_with('#') {
                continue;
            }
            let kept: String = trimmed.chars().take(OUTCOME_LINE_CHARS_MAX).collect();
            if VERDICT_MARKERS
                .iter()
                .any(|marker| trimmed.contains(marker))
            {
                if marked.len() < OUTCOME_LINES_PER_PHASE_MAX {
                    marked.push(kept);
                }
            } else if plain.len() < 2 {
                plain.push(kept);
            }
        }
    }
    if marked.is_empty() { plain } else { marked }
}

/// The tail of a verdict-shaped line: the text after the first
/// ':' or '—' that follows a verdict keyword, if the line is
/// verdict-shaped at all.
/// Byte index of the first case-insensitive occurrence of an
/// ASCII keyword in `line`, found char-wise so the index is
/// always a char boundary of the original string.
fn find_keyword_ci(line: &str, keyword: &str) -> Option<usize> {
    let keyword_chars: Vec<char> = keyword.chars().collect();
    let line_chars: Vec<(usize, char)> = line.char_indices().collect();
    if keyword_chars.is_empty() || line_chars.len() < keyword_chars.len() {
        return None;
    }
    for start in 0..=(line_chars.len() - keyword_chars.len()) {
        let matches = keyword_chars
            .iter()
            .enumerate()
            .all(|(offset, kc)| line_chars[start + offset].1.to_ascii_lowercase() == *kc);
        if matches {
            return Some(line_chars[start].0);
        }
    }
    None
}

fn verdict_tail(line: &str) -> Option<&str> {
    // Find the keyword char-wise on the original line (case
    // preserved: the out-of-taxonomy check needs true case, and
    // lowercasing a copy can shift byte offsets, so indices from
    // a lowered copy must never slice the original).
    let keyword_at = ["verdict", "outcome", "disposition"]
        .iter()
        .filter_map(|keyword| find_keyword_ci(line, keyword))
        .min()?;
    let after_keyword = &line[keyword_at..];
    let sep_at = after_keyword
        .find(':')
        .or_else(|| after_keyword.find('—'))?;
    let sep_len = after_keyword[sep_at..]
        .chars()
        .next()
        .map_or(1, |c| c.len_utf8());
    Some(after_keyword[sep_at + sep_len..].trim())
}

/// Derive the outcome per the stated rules (see crate docs).
/// Per verdict-shaped line: the tail's first word decides — a token
/// classifies the line; an all-caps non-token word is an
/// out-of-taxonomy candidate; otherwise any token in the line
/// classifies it. Globally the last classifying line wins; an
/// out-of-taxonomy candidate is reported only when no line
/// classifies (so prose like "Verdict: the design HOLDS" — tail
/// word "the" — produces no signal at all).
fn parse_outcome(lines: &[&str], list_span: Option<(usize, usize)>) -> OutcomeParse {
    let mut classified: Option<OutcomeClass> = None;
    let mut out_of_taxonomy: Option<String> = None;
    for line in lines {
        let Some(tail) = verdict_tail(line) else {
            continue;
        };
        let tail_words = words(tail);
        if let Some(first) = tail_words.first() {
            if let Some(found) = OutcomeClass::from_token(first) {
                classified = Some(found);
                continue;
            }
            if out_of_taxonomy.is_none()
                && first.len() >= 3
                && first.chars().all(|c| c.is_ascii_uppercase() || c == '-')
            {
                out_of_taxonomy = Some((*first).to_string());
            }
        }
        if let Some(found) = words(line)
            .iter()
            .find_map(|word| OutcomeClass::from_token(word))
        {
            classified = Some(found);
        }
    }
    if let Some(found) = classified {
        return OutcomeParse::Classified(found);
    }
    if let Some(word) = out_of_taxonomy {
        return OutcomeParse::OutOfTaxonomy(word);
    }
    // Fallback A: last outcome token in the final 20 lines.
    let tail_start = lines.len().saturating_sub(20);
    for line in lines[tail_start..].iter().rev() {
        if let Some(found) = words(line)
            .iter()
            .rev()
            .find_map(|word| OutcomeClass::from_token(word))
        {
            return OutcomeParse::Classified(found);
        }
    }
    // Fallback B: most frequent token outside the phase list;
    // ties break toward the latest last occurrence.
    let mut best: Option<(usize, usize, OutcomeClass)> = None;
    for class in OutcomeClass::ALL {
        let mut count = 0usize;
        let mut last_seen = 0usize;
        for (idx, line) in lines.iter().enumerate() {
            if let Some((start, end)) = list_span {
                if idx >= start && idx < end {
                    continue;
                }
            }
            if contains_word(line, class.token()) {
                count += 1;
                last_seen = idx;
            }
        }
        if count > 0 {
            let candidate = (count, last_seen, class);
            if best.is_none() || candidate > best.unwrap() {
                best = Some(candidate);
            }
        }
    }
    match best {
        Some((_, _, class)) => OutcomeParse::Classified(class),
        None => OutcomeParse::Missing,
    }
}

/// Ordered task-class keyword rules over a text window.
fn classify(window: &str) -> Option<TaskClass> {
    let low = window.to_lowercase();
    let rules: [(&str, TaskClass); 10] = [
        ("landing", TaskClass::LandingPush),
        ("extraction", TaskClass::ExtractionRe),
        ("battery", TaskClass::BatteryTest),
        ("smoke eval", TaskClass::BatteryTest),
        ("audit", TaskClass::ReviewAudit),
        ("review", TaskClass::ReviewAudit),
        ("design", TaskClass::Design),
        ("survey", TaskClass::Docs),
        ("spike", TaskClass::Research),
        ("evaluation", TaskClass::Research),
    ];
    for (needle, class) in rules {
        if low.contains(needle) {
            return Some(class);
        }
    }
    None
}

/// Snap a byte offset down to the nearest char boundary at or
/// before it (for slicing fixed-width windows out of UTF-8 text).
fn snap_boundary_down(text: &str, mut at: usize) -> usize {
    if at > text.len() {
        at = text.len();
    }
    while at > 0 && !text.is_char_boundary(at) {
        at -= 1;
    }
    at
}

fn parse_broker_class(text: &str) -> BrokerClass {
    let low = text.to_lowercase();
    let mut saw_broker = false;
    let mut from = 0usize;
    while let Some(found) = low[from..].find("broker") {
        saw_broker = true;
        let at = from + found;
        let window_start = snap_boundary_down(&low, at.saturating_sub(60));
        let window_end = snap_boundary_down(&low, (at + 66).min(low.len()));
        let window = &low[window_start..window_end];
        if contains_word(window, "cpu") {
            return BrokerClass::Cpu;
        }
        if contains_word(window, "gpu") {
            return BrokerClass::Gpu;
        }
        from = at + 6;
    }
    if saw_broker {
        BrokerClass::Unknown
    } else {
        BrokerClass::None
    }
}

fn parse_content_label(text: &str) -> Option<String> {
    for marker in ["content_label", "content label"] {
        if let Some(found) = text.find(marker) {
            let tail = &text[found + marker.len()..];
            let tail = tail.trim_start_matches([' ', ':', '=']);
            let word: String = tail
                .chars()
                .take_while(|c| c.is_ascii_lowercase() || *c == '-')
                .collect();
            if ["sfw", "nsfw", "nsfw-pure"].contains(&word.as_str()) {
                return Some(word);
            }
            return None;
        }
    }
    None
}

fn parse_seal(text: &str) -> Option<String> {
    let marker = "record-seal/1 sha256=";
    let found = text.find(marker)?;
    let tail = &text[found + marker.len()..];
    let sha: String = tail.chars().take(64).collect();
    if sha.len() == 64 && sha.chars().all(|c| c.is_ascii_hexdigit()) {
        Some(sha)
    } else {
        None
    }
}

/// Parse one record's full text into derived facts.
///
/// Contract: pure and deterministic; never panics on malformed
/// input — malformed structure yields empty/`Missing` fields, which
/// the grouping path treats honestly (quarantine), never defaults.
pub fn parse_record(text: &str, origin_lane: &str) -> RecordFacts {
    let lines: Vec<&str> = text.lines().collect();
    let title = lines
        .iter()
        .find(|line| line.starts_with("# "))
        .map(|line| line[2..].trim().to_string())
        .unwrap_or_default();
    let spans = section_spans(&lines);
    let list_span = spans
        .iter()
        .find(|(head, _, _)| is_phase_list_heading(head))
        .map(|(_, start, end)| (*start, *end));
    let phase_pairs = parse_phases(&lines);
    let phases: Vec<PhaseFact> = phase_pairs
        .iter()
        .map(|(id, name)| PhaseFact {
            id: *id,
            name: name.clone(),
            outcome_lines: phase_outcome_lines(&lines, &spans, *id),
        })
        .collect();
    let outcome = parse_outcome(&lines, list_span);
    let head_window: String = lines
        .iter()
        .take(60)
        .copied()
        .collect::<Vec<_>>()
        .join("\n");
    let (task_class, from_title) = match classify(&title) {
        Some(class) => (class, true),
        None => match classify(&head_window) {
            Some(class) => (class, false),
            None => (TaskClass::Unclassified, false),
        },
    };
    RecordFacts {
        title,
        origin_lane: origin_lane.to_string(),
        seal_sha: parse_seal(text),
        phases,
        outcome,
        task_class,
        task_class_from_title: from_title,
        broker_class: parse_broker_class(text),
        content_label: parse_content_label(text),
    }
}
