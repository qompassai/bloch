//! Prompts primitive — pilot (conventions audit §4, Owner ruling
//! 2026-12-12: "Expose prompts — one server as pilot").
//!
//! Exactly three prompts, each derived from the skill of record
//! (`local-bloch`, Workflow section) — no invented workflows:
//!
//! - `file-a-lesson` — skill Workflow 1–3 (propose with birth
//!   metadata, keep the returned hash, promote only through
//!   `memory_promote`).
//! - `recall-memory` — the skill's recall / check-what-may-cross
//!   pattern over `memory_search` / `memory_get`, lane wall applied.
//! - `reclassify-memory` — skill Workflow 4 (declare
//!   `reclassify_to`, expect the tap scope to bind, record the
//!   authorising ruling).
//!
//! Measurement (the pilot exists to produce consumption evidence):
//! every `prompts/list` and `prompts/get` handled by the server is
//! appended as one JSON line to the prompts-invocation ledger at
//! `$XDG_DATA_HOME/bloch/prompts-ledger.jsonl` (fallback
//! `~/.local/share/bloch/prompts-ledger.jsonl`). Fields: `ts_epoch`
//! (UTC seconds), `method`, `prompt` (get only), `client` (the
//! client implementation name/version from the session's
//! `initialize`). Argument values are never recorded. The review
//! census and decision rule are recorded in the conventions audit
//! (AUDIT.md §4 addendum, 2026-12-12). A ledger write failure is
//! reported on stderr and never fails the prompt call it measures.

use std::fs::OpenOptions;
use std::io::Write;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use rmcp::model::{
    GetPromptResult, Prompt, PromptArgument, PromptMessage, RequestMetaObject, Role,
};
use rmcp::service::RequestContext;
use rmcp::RoleServer;
use serde_json::{Map, Value};

/// The three pilot prompts, in presentation order.
pub fn prompt_definitions() -> Vec<Prompt> {
    vec![
        Prompt::new(
            "file-a-lesson",
            Some(
                "File a lesson in fleet memory under lane law: propose with complete \
                 birth metadata, keep the returned content_sha256, promote only \
                 through memory_promote.",
            ),
            Some(vec![
                PromptArgument::new("origin_lane")
                    .with_description("The lane the lesson originates from (birth metadata, from birth).")
                    .with_required(true),
                PromptArgument::new("content_label")
                    .with_description("Content label from the closed set (birth metadata, from birth).")
                    .with_required(true),
                PromptArgument::new("lesson")
                    .with_description("The lesson text to file.")
                    .with_required(true),
                PromptArgument::new("evidence")
                    .with_description("The evidence the lesson rests on (e.g. the lane record it cites).")
                    .with_required(false),
            ]),
        )
        .with_title("File a lesson in fleet memory"),
        Prompt::new(
            "recall-memory",
            Some(
                "Recall what fleet memory holds on a topic, with the lane wall applied \
                 to the asking lane: what may cross, what may not, refusals read by name.",
            ),
            Some(vec![
                PromptArgument::new("topic")
                    .with_description("The topic to recall from fleet memory.")
                    .with_required(true),
                PromptArgument::new("asking_lane")
                    .with_description("The lane asking, for the lane-wall check. Omit only if undeterminable — that fails closed.")
                    .with_required(false),
            ]),
        )
        .with_title("Recall what fleet memory holds"),
        Prompt::new(
            "reclassify-memory",
            Some(
                "Reclassify a memory candidate across lanes under lane law: declare \
                 reclassify_to, expect the Owner tap scope to bind, record the \
                 authorising ruling.",
            ),
            Some(vec![
                PromptArgument::new("candidate")
                    .with_description("The memory candidate to reclassify (its identifier or path).")
                    .with_required(true),
                PromptArgument::new("reclassify_to")
                    .with_description("The target content label from the closed set.")
                    .with_required(true),
                PromptArgument::new("ruling")
                    .with_description("The Owner/Pax ruling that authorises this reclassification.")
                    .with_required(true),
            ]),
        )
        .with_title("Reclassify a memory candidate across lanes"),
    ]
}

/// Why a prompt could not be rendered. Each variant is a typed
/// refusal the handler maps to `invalid_params` — a refusal is the
/// gate working, not an obstacle to route around.
#[derive(Debug, PartialEq)]
pub enum RenderError {
    UnknownPrompt(String),
    MissingArgument { prompt: String, argument: String },
    InvalidArgument { prompt: String, argument: String },
}

impl std::fmt::Display for RenderError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RenderError::UnknownPrompt(name) => write!(f, "unknown prompt: {name}"),
            RenderError::MissingArgument { prompt, argument } => {
                write!(f, "prompt {prompt}: missing required argument: {argument}")
            }
            RenderError::InvalidArgument { prompt, argument } => {
                write!(f, "prompt {prompt}: argument {argument} must be a string")
            }
        }
    }
}

impl std::error::Error for RenderError {}

fn required_arg<'a>(
    prompt: &str,
    args: &'a Map<String, Value>,
    name: &str,
) -> Result<&'a str, RenderError> {
    match args.get(name) {
        None => Err(RenderError::MissingArgument {
            prompt: prompt.to_string(),
            argument: name.to_string(),
        }),
        Some(Value::String(s)) => Ok(s.as_str()),
        Some(_) => Err(RenderError::InvalidArgument {
            prompt: prompt.to_string(),
            argument: name.to_string(),
        }),
    }
}

fn optional_arg<'a>(
    prompt: &str,
    args: &'a Map<String, Value>,
    name: &str,
) -> Result<Option<&'a str>, RenderError> {
    match args.get(name) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(s)) => Ok(Some(s.as_str())),
        Some(_) => Err(RenderError::InvalidArgument {
            prompt: prompt.to_string(),
            argument: name.to_string(),
        }),
    }
}

/// Render one prompt by name. Bodies derive from the `local-bloch`
/// skill's Mechanism + Workflow text; argument values are
/// substituted verbatim.
pub fn render_prompt(
    name: &str,
    args: &Map<String, Value>,
) -> Result<GetPromptResult, RenderError> {
    let body = match name {
        "file-a-lesson" => {
            let origin_lane = required_arg(name, args, "origin_lane")?;
            let content_label = required_arg(name, args, "content_label")?;
            let lesson = required_arg(name, args, "lesson")?;
            let evidence = optional_arg(name, args, "evidence")?.unwrap_or(
                "not supplied — if the lesson's evidence is a lane outcome, its lane \
                 record must exist; where the record does not exist, the candidate's \
                 verification is missing by shape and is filed as such, never on the \
                 strength of the lane's artefacts",
            );
            format!(
                "File this lesson in fleet memory (bloch) under lane law, following \
                 the bloch workflow exactly.\n\n\
                 Lesson: {lesson}\n\
                 Origin lane: {origin_lane}\n\
                 Content label: {content_label}\n\
                 Evidence: {evidence}\n\n\
                 1. Propose with complete birth metadata: call memory_propose with \
                 the lesson, origin_lane, and content_label — birth metadata from \
                 birth. Labels are a closed set; an unlabelled candidate refuses by \
                 name (unlabelled_outcome, unlabeled_candidate, \
                 missing_verification, missing_result). Keep the content_sha256 \
                 that memory_propose returns.\n\
                 2. Read every refusal by name — a refusal is the gate working, not \
                 an obstacle to route around. Never hand-copy a candidate into a \
                 target repo: that bypasses hash, wall, and attestation in one \
                 move.\n\
                 3. Promote only through memory_promote, passing the content_sha256 \
                 from step 1; memory_promote verifies it and returns the \
                 attestation. Per-act Owner tap is required only for cross-lane and \
                 reclassification promotions; same-lane promotions flow on cert + \
                 decide() alone. Undeterminable lane movement fails closed to \
                 tap-required."
            )
        }
        "recall-memory" => {
            let topic = required_arg(name, args, "topic")?;
            let asking_lane = optional_arg(name, args, "asking_lane")?.unwrap_or(
                "not stated — treat lane movement as undeterminable, which fails \
                 closed",
            );
            format!(
                "Recall what fleet memory (bloch) holds on this topic, and what may \
                 cross to the asking lane.\n\n\
                 Topic: {topic}\n\
                 Asking lane: {asking_lane}\n\n\
                 1. Search with memory_search for the topic, then read the full \
                 entries with memory_get. Report what is actually held, with each \
                 entry's origin lane, content label, and content_sha256 — never a \
                 summary from memory of what bloch probably holds.\n\
                 2. Apply the lane wall before repeating anything across lanes: \
                 sharing is governed by CONTENT label, not origin. NSFW-pure never \
                 crosses to qompassai; NTRanch-origin crosses only when SFW (origin \
                 kept); SFW may flow into NTRanch. If the asking lane may not \
                 receive an entry, say so by name instead of relaying it.\n\
                 3. Read every refusal by name — a refusal is the gate working, not \
                 an obstacle to route around."
            )
        }
        "reclassify-memory" => {
            let candidate = required_arg(name, args, "candidate")?;
            let reclassify_to = required_arg(name, args, "reclassify_to")?;
            let ruling = required_arg(name, args, "ruling")?;
            format!(
                "Reclassify a fleet-memory candidate (bloch) under lane law.\n\n\
                 Candidate: {candidate}\n\
                 Reclassify to: {reclassify_to}\n\
                 Authorising ruling: {ruling}\n\n\
                 1. Reclassification — above all nsfw to sfw — is a gated Pax/Owner \
                 act. The authorising ruling above is the authority; if it does not \
                 plainly cover this candidate and this target label, stop and say so \
                 rather than proceeding.\n\
                 2. Promote through memory_promote only, declaring reclassify_to; \
                 never hand-copy the candidate into a target repo — that bypasses \
                 hash, wall, and attestation in one move. Expect the Owner tap \
                 scope to bind: per-act Owner tap is required for cross-lane and \
                 reclassification promotions.\n\
                 3. memory_promote verifies the proposal's content_sha256 and \
                 returns the attestation; read every refusal by name \
                 (proposal_hash_missing and proposal_hash_mismatch are the hash \
                 refusals) — a refusal is the gate working, not an obstacle to \
                 route around.\n\
                 4. The record of this act names the ruling that authorised it."
            )
        }
        other => return Err(RenderError::UnknownPrompt(other.to_string())),
    };
    let description = prompt_definitions()
        .into_iter()
        .find(|p| p.name == name)
        .and_then(|p| p.description);
    Ok(
        GetPromptResult::new(vec![PromptMessage::new_text(Role::User, body)])
            .with_description(description.unwrap_or_default()),
    )
}

/// The prompts-invocation ledger path: `$XDG_DATA_HOME/bloch/`
/// when XDG_DATA_HOME is set and absolute, else
/// `~/.local/share/bloch/` (the XDG per-user fallback).
pub fn ledger_path() -> PathBuf {
    let base = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")));
    match base {
        Some(b) => b.join("bloch").join("prompts-ledger.jsonl"),
        None => PathBuf::from("prompts-ledger.jsonl"),
    }
}

/// Append one invocation line to the ledger at `path`. Returns the
/// I/O outcome so tests can assert on it; the server-facing wrapper
/// ([`record_invocation`]) reports failures on stderr and never
/// propagates them — measurement must not break the feature it
/// measures.
fn record_invocation_at(
    path: &std::path::Path,
    method: &str,
    prompt: Option<&str>,
    client: Option<&str>,
) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let ts_epoch = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let entry = serde_json::json!({
        "ts_epoch": ts_epoch,
        "method": method,
        "prompt": prompt,
        "client": client,
    });
    let mut file = OpenOptions::new().create(true).append(true).open(path)?;
    writeln!(file, "{entry}")
}

/// The client label for the ledger: implementation name + version.
/// The modern era carries client identity per request in `_meta`
/// (`io.modelcontextprotocol/clientInfo`) — the primary source; the
/// `initialize`-era peer info is the fallback.
pub fn client_label(
    meta: Option<&RequestMetaObject>,
    context: &RequestContext<RoleServer>,
) -> Option<String> {
    if let Some(info) = meta.and_then(|m| m.client_info()) {
        return Some(format!("{} {}", info.name, info.version));
    }
    context
        .peer
        .peer_info()
        .map(|info| format!("{} {}", info.client_info.name, info.client_info.version))
}

/// Record one prompts invocation in the ledger (see module docs).
pub fn record_invocation(method: &str, prompt: Option<&str>, client: Option<&str>) {
    if let Err(e) = record_invocation_at(&ledger_path(), method, prompt, client) {
        eprintln!("bloch: prompts ledger write failed: {e}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(pairs: &[(&str, &str)]) -> Map<String, Value> {
        pairs
            .iter()
            .map(|(k, v)| (k.to_string(), Value::String(v.to_string())))
            .collect()
    }

    fn body_of(result: &GetPromptResult) -> String {
        result.messages[0]
            .content
            .as_text()
            .expect("prompt body is text content")
            .text
            .clone()
    }

    // --- validation half ---

    #[test]
    fn definitions_are_exactly_the_three_pilot_prompts() {
        let defs = prompt_definitions();
        let names: Vec<&str> = defs.iter().map(|p| p.name.as_str()).collect();
        assert_eq!(
            names,
            ["file-a-lesson", "recall-memory", "reclassify-memory"]
        );
        for def in &defs {
            let args = def.arguments.as_ref().expect("arguments declared");
            assert!(
                args.iter().any(|a| a.required == Some(true)),
                "{} declares at least one required argument",
                def.name
            );
            assert!(def.description.is_some(), "{} is described", def.name);
            assert!(def.title.is_some(), "{} carries a title", def.name);
        }
    }

    #[test]
    fn file_a_lesson_renders_the_skill_workflow() {
        let result = render_prompt(
            "file-a-lesson",
            &args(&[
                ("origin_lane", "qompass"),
                ("content_label", "sfw"),
                ("lesson", "Always seal the record."),
                ("evidence", "lane record X"),
            ]),
        )
        .expect("renders");
        let body = body_of(&result);
        assert!(body.contains("Always seal the record."));
        assert!(body.contains("memory_propose"));
        assert!(body.contains("memory_promote"));
        assert!(body.contains("content_sha256"));
        assert!(body.contains("Owner tap"));
    }

    #[test]
    fn recall_memory_renders_the_lane_wall() {
        let result = render_prompt(
            "recall-memory",
            &args(&[("topic", "broker fairness"), ("asking_lane", "qompass")]),
        )
        .expect("renders");
        let body = body_of(&result);
        assert!(body.contains("broker fairness"));
        assert!(body.contains("memory_search"));
        assert!(body.contains("NSFW-pure never crosses to qompassai"));
    }

    #[test]
    fn reclassify_memory_renders_the_tap_scope() {
        let result = render_prompt(
            "reclassify-memory",
            &args(&[
                ("candidate", "cand-1"),
                ("reclassify_to", "sfw"),
                ("ruling", "Owner ruling 2026-12-12"),
            ]),
        )
        .expect("renders");
        let body = body_of(&result);
        assert!(body.contains("reclassify_to"));
        assert!(body.contains("Owner ruling 2026-12-12"));
        assert!(body.contains("proposal_hash_mismatch"));
    }

    #[test]
    fn ledger_appends_parseable_json_lines() {
        let dir =
            std::env::temp_dir().join(format!("bloch-prompts-ledger-test-{}", std::process::id()));
        let path = dir.join("prompts-ledger.jsonl");
        record_invocation_at(&path, "prompts/list", None, Some("probe 0")).expect("first write");
        record_invocation_at(&path, "prompts/get", Some("recall-memory"), Some("probe 0"))
            .expect("second write");
        let text = std::fs::read_to_string(&path).expect("ledger readable");
        let lines: Vec<Value> = text
            .lines()
            .map(|l| serde_json::from_str(l).expect("each line is JSON"))
            .collect();
        assert_eq!(lines.len(), 2);
        assert_eq!(lines[0]["method"], "prompts/list");
        assert_eq!(lines[1]["prompt"], "recall-memory");
        assert!(lines[1]["ts_epoch"].as_u64().is_some());
        std::fs::remove_dir_all(&dir).ok();
    }

    // --- adversarial half ---

    #[test]
    fn unknown_prompt_is_a_typed_refusal() {
        let err = render_prompt("memory_propose", &args(&[])).unwrap_err();
        assert_eq!(
            err,
            RenderError::UnknownPrompt("memory_propose".to_string())
        );
    }

    #[test]
    fn missing_required_argument_is_named() {
        let err = render_prompt(
            "file-a-lesson",
            &args(&[("origin_lane", "qompass"), ("content_label", "sfw")]),
        )
        .unwrap_err();
        assert_eq!(
            err,
            RenderError::MissingArgument {
                prompt: "file-a-lesson".to_string(),
                argument: "lesson".to_string()
            }
        );
    }

    #[test]
    fn non_string_argument_is_refused_not_panicked() {
        let mut map = Map::new();
        map.insert("topic".to_string(), Value::Number(7.into()));
        let err = render_prompt("recall-memory", &map).unwrap_err();
        assert_eq!(
            err,
            RenderError::InvalidArgument {
                prompt: "recall-memory".to_string(),
                argument: "topic".to_string()
            }
        );
    }

    #[test]
    fn ledger_failure_is_an_error_value_not_a_panic() {
        // Parent path is a regular file: create_dir_all must fail,
        // and the failure must surface as an Err, never a panic.
        let dir = std::env::temp_dir().join(format!(
            "bloch-prompts-ledger-blocked-{}",
            std::process::id()
        ));
        std::fs::create_dir_all(&dir).expect("setup dir");
        let blocker = dir.join("blocker");
        std::fs::write(&blocker, b"x").expect("setup file");
        let path = blocker.join("prompts-ledger.jsonl");
        assert!(record_invocation_at(&path, "prompts/list", None, None).is_err());
        std::fs::remove_dir_all(&dir).ok();
    }
}
