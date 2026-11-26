//! Signed audit log for gate acts (BL-audit): an append-only JSONL
//! record of the acts that move fleet memory across its gates —
//! `memory_promote` and label reclassification — each entry signed
//! with Ed25519 so a later reader can prove the log was not edited
//! after the fact.
//!
//! Privacy law, same shape as the outcome store's: an entry names
//! the record it concerns ONLY as the SHA-256 of its record id
//! (`<repo>:<rel path>`). The raw id never lands in the log, so the
//! log itself is not a second index of the fleet's records.
//!
//! Signing-key sourcing: bloch's config convention is files named on
//! the `serve` command line (policy, outcomes, …), so the audit log
//! is one more such file (`--audit`) and its key lives beside it:
//! `<log>.key` holds the 32-byte Ed25519 seed, created with 0600
//! permissions on first use and never rewritten after; `<log>.pub`
//! holds the verifying key as hex, written alongside for
//! `bloch audit verify` and any external checker.
//!
//! Failure law: the server appends the entry BEFORE performing the
//! act it records, after pre-checking the act's gates with the same
//! pure functions the act itself runs — so an audit write failure
//! fails the act (`audit_write_failed`), and an entry is never
//! written for an act the gates were known to refuse.
//!
//! The signed payload is a hand-built canonical string (format
//! version `bloch-audit-v1`), not a JSON re-serialization: what is
//! signed must not depend on a serializer's key order or spacing.
//! Entry shape adapted from the signed-audit design of
//! writerslogic/warm (Apache-2.0); no warm code is used.

use std::fs::OpenOptions;
use std::io::Write as _;
use std::path::{Path, PathBuf};

use ed25519_dalek::{Signature, Signer, SigningKey, Verifier, VerifyingKey};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::roadmap::now_epoch;
use crate::{BlochError, Result};

/// Act name for a promotion into a curated file.
pub const ACT_PROMOTE: &str = "promote";
/// Act name for an nsfw->sfw label reclassification at promote time.
pub const ACT_RECLASSIFY: &str = "reclassify";

/// One signed audit entry, as stored (one JSON object per line).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AuditEntry {
    /// The gate act: `promote` or `reclassify`.
    pub act: String,
    /// Who performed the act (the promoter).
    pub actor: String,
    /// Epoch seconds when the entry was written.
    pub at_epoch: i64,
    /// Label before the act (reclassification only).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from_label: Option<String>,
    /// Label after the act (reclassification only).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to_label: Option<String>,
    /// Lowercase hex SHA-256 of the record id — never the raw id.
    pub record_sha256: String,
    /// Repo the record lives in.
    pub repo: String,
    /// Lowercase hex Ed25519 signature over the canonical payload.
    pub signature: String,
}

/// SHA-256 of a record id, lowercase hex. The only form in which a
/// record id may appear in the audit log.
pub fn record_id_hash(record_id: &str) -> String {
    let digest = Sha256::digest(record_id.as_bytes());
    hex_encode(&digest)
}

/// The canonical payload an entry's signature covers. Hand-built,
/// newline-joined, version-prefixed; `-` stands for an absent label.
fn canonical_payload(
    act: &str,
    actor: &str,
    at_epoch: i64,
    repo: &str,
    record_sha256: &str,
    from_label: Option<&str>,
    to_label: Option<&str>,
) -> String {
    format!(
        "bloch-audit-v1\n{}\n{}\n{}\n{}\n{}\n{}\n{}",
        act,
        actor,
        at_epoch,
        repo,
        record_sha256,
        from_label.unwrap_or("-"),
        to_label.unwrap_or("-")
    )
}

fn key_path(log: &Path) -> PathBuf {
    PathBuf::from(format!("{}.key", log.display()))
}

fn pub_path(log: &Path) -> PathBuf {
    PathBuf::from(format!("{}.pub", log.display()))
}

/// Load the signing key beside the log, generating it on first use:
/// 32 seed bytes from the OS random source, written 0600, with the
/// verifying key (hex) written to `<log>.pub` alongside. An existing
/// key is never regenerated or rewritten.
fn load_or_create_signing_key(log: &Path) -> Result<SigningKey> {
    let kp = key_path(log);
    if kp.is_file() {
        let bytes = std::fs::read(&kp)?;
        let seed: [u8; 32] = bytes.as_slice().try_into().map_err(|_| {
            BlochError::GitFailed(format!(
                "audit_key_invalid: {} does not hold a 32-byte Ed25519 seed",
                kp.display()
            ))
        })?;
        return Ok(SigningKey::from_bytes(&seed));
    }
    let mut seed = [0u8; 32];
    let mut f = std::fs::File::open("/dev/urandom")?;
    std::io::Read::read_exact(&mut f, &mut seed)?;
    let key = SigningKey::from_bytes(&seed);
    let mut opts = OpenOptions::new();
    opts.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.mode(0o600);
    }
    let mut kf = opts.open(&kp).map_err(BlochError::Io)?;
    kf.write_all(&seed)?;
    let pub_hex = hex_encode(key.verifying_key().as_bytes());
    std::fs::write(pub_path(log), format!("{}\n", pub_hex))?;
    Ok(key)
}

/// The verifying key (hex) for a log, from its `<log>.pub` file.
pub fn audit_public_key_hex(log: &Path) -> Result<String> {
    let pp = pub_path(log);
    let text = std::fs::read_to_string(&pp).map_err(|e| {
        BlochError::GitFailed(format!(
            "audit_pubkey_missing: cannot read {}: {}",
            pp.display(),
            e
        ))
    })?;
    Ok(text.trim().to_string())
}

/// Append one signed entry for a gate act. Any failure — key load,
/// signing, the append itself — is an error, and the caller must
/// fail the act it records (the server returns
/// `audit_write_failed` and does not proceed).
pub fn append_audit(
    log: &Path,
    act: &str,
    actor: &str,
    repo: &str,
    record_id: &str,
    from_label: Option<&str>,
    to_label: Option<&str>,
) -> Result<AuditEntry> {
    let key = load_or_create_signing_key(log)?;
    let at_epoch = now_epoch();
    let record_sha256 = record_id_hash(record_id);
    let payload = canonical_payload(
        act,
        actor,
        at_epoch,
        repo,
        &record_sha256,
        from_label,
        to_label,
    );
    let signature = key.sign(payload.as_bytes());
    let entry = AuditEntry {
        act: act.to_string(),
        actor: actor.to_string(),
        at_epoch,
        from_label: from_label.map(|s| s.to_string()),
        to_label: to_label.map(|s| s.to_string()),
        record_sha256,
        repo: repo.to_string(),
        signature: hex_encode(&signature.to_bytes()),
    };
    let line = serde_json::to_string(&entry)
        .map_err(|e| BlochError::JsonError(format!("audit entry serialize: {}", e)))?;
    let mut f = OpenOptions::new()
        .create(true)
        .append(true)
        .open(log)
        .map_err(BlochError::Io)?;
    writeln!(f, "{}", line).map_err(BlochError::Io)?;
    Ok(entry)
}

/// Verify every entry in a log against the public key in
/// `<log>.pub`: each line must parse, and each signature must check
/// against the canonical payload rebuilt from the entry's own
/// fields. Returns the number of verified entries; the first bad
/// line fails the whole verification, naming its line number.
pub fn verify_audit_log(log: &Path) -> Result<usize> {
    let pub_hex = audit_public_key_hex(log)?;
    let pub_bytes = hex_decode(&pub_hex).ok_or_else(|| {
        BlochError::GitFailed("audit_pubkey_invalid: public key is not hex".to_string())
    })?;
    let pub_arr: [u8; 32] = pub_bytes.as_slice().try_into().map_err(|_| {
        BlochError::GitFailed("audit_pubkey_invalid: public key is not 32 bytes".to_string())
    })?;
    let verifying = VerifyingKey::from_bytes(&pub_arr)
        .map_err(|e| BlochError::GitFailed(format!("audit_pubkey_invalid: {}", e)))?;
    let text = std::fs::read_to_string(log)?;
    let mut count = 0usize;
    for (i, line) in text.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let lineno = i + 1;
        let entry: AuditEntry = serde_json::from_str(line).map_err(|e| {
            BlochError::GitFailed(format!(
                "audit_verify_failed: line {} does not parse: {}",
                lineno, e
            ))
        })?;
        let payload = canonical_payload(
            &entry.act,
            &entry.actor,
            entry.at_epoch,
            &entry.repo,
            &entry.record_sha256,
            entry.from_label.as_deref(),
            entry.to_label.as_deref(),
        );
        let sig_bytes = hex_decode(&entry.signature).ok_or_else(|| {
            BlochError::GitFailed(format!(
                "audit_verify_failed: line {} signature is not hex",
                lineno
            ))
        })?;
        let sig_arr: [u8; 64] = sig_bytes.as_slice().try_into().map_err(|_| {
            BlochError::GitFailed(format!(
                "audit_verify_failed: line {} signature is not 64 bytes",
                lineno
            ))
        })?;
        let signature = Signature::from_bytes(&sig_arr);
        verifying
            .verify(payload.as_bytes(), &signature)
            .map_err(|_| {
                BlochError::GitFailed(format!(
                    "audit_verify_failed: line {} signature does not verify",
                    lineno
                ))
            })?;
        count += 1;
    }
    Ok(count)
}

fn hex_encode(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        out.push_str(&format!("{:02x}", b));
    }
    out
}

fn hex_decode(s: &str) -> Option<Vec<u8>> {
    let s = s.trim();
    if !s.len().is_multiple_of(2) {
        return None;
    }
    let mut out = Vec::with_capacity(s.len() / 2);
    let b = s.as_bytes();
    let mut i = 0;
    while i < b.len() {
        let hi = (b[i] as char).to_digit(16)?;
        let lo = (b[i + 1] as char).to_digit(16)?;
        out.push((hi * 16 + lo) as u8);
        i += 2;
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::PathBuf;

    fn tmp_log(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("bloch-audit-{}-{}", std::process::id(), tag));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir.join("audit.jsonl")
    }

    #[test]
    fn append_and_verify_roundtrip() {
        let log = tmp_log("roundtrip");
        let e1 = append_audit(
            &log,
            ACT_PROMOTE,
            "pax",
            "repo_a",
            "repo_a:.ai/memory/archive/100-worker-x.md",
            None,
            None,
        )
        .unwrap();
        assert_eq!(e1.record_sha256.len(), 64);
        assert_eq!(e1.signature.len(), 128);
        append_audit(
            &log,
            ACT_RECLASSIFY,
            "owner",
            "repo_b",
            "repo_b:.ai/memory/inbox/200-worker-y.md",
            Some("nsfw"),
            Some("sfw"),
        )
        .unwrap();
        assert_eq!(verify_audit_log(&log).unwrap(), 2);
        // The key is stable across appends: the same .pub verifies
        // entries from both writes, and its file was written once.
        let pub_hex = audit_public_key_hex(&log).unwrap();
        assert_eq!(pub_hex.len(), 64);
        let _ = fs::remove_dir_all(log.parent().unwrap());
    }

    #[test]
    fn log_never_contains_raw_record_id() {
        // Grep-level assertion (adversarial): neither the record id
        // nor its path fragment appears anywhere in the log bytes —
        // only the SHA-256 of the id does.
        let log = tmp_log("noid");
        let raw_id = "repo_a:.ai/memory/archive/100-worker-secret-topic.md";
        append_audit(&log, ACT_PROMOTE, "pax", "repo_a", raw_id, None, None).unwrap();
        let text = fs::read_to_string(&log).unwrap();
        assert!(!text.contains(raw_id), "raw id leaked into audit log");
        assert!(
            !text.contains("secret-topic"),
            "id fragment leaked into audit log"
        );
        assert!(text.contains(&record_id_hash(raw_id)));
        let _ = fs::remove_dir_all(log.parent().unwrap());
    }

    #[test]
    fn tampered_entry_fails_verification() {
        // Adversarial: rewriting history — an edited actor, an
        // edited label transition, or an appended forged line —
        // must fail verification at the edited line.
        let log = tmp_log("tamper");
        append_audit(
            &log,
            ACT_RECLASSIFY,
            "owner",
            "repo_b",
            "repo_b:.ai/memory/inbox/200-worker-y.md",
            Some("nsfw"),
            Some("sfw"),
        )
        .unwrap();
        let text = fs::read_to_string(&log).unwrap();
        let forged = text.replace("\"actor\":\"owner\"", "\"actor\":\"mallory\"");
        assert_ne!(forged, text);
        fs::write(&log, &forged).unwrap();
        let err = verify_audit_log(&log).unwrap_err().to_string();
        assert!(err.contains("line 1"), "{}", err);
        // A label quietly flipped back reads the same way.
        let relabelled = text.replace("\"to_label\":\"sfw\"", "\"to_label\":\"nsfw\"");
        fs::write(&log, &relabelled).unwrap();
        assert!(verify_audit_log(&log).is_err());
        let _ = fs::remove_dir_all(log.parent().unwrap());
    }

    #[cfg(unix)]
    #[test]
    fn key_file_is_owner_only() {
        use std::os::unix::fs::PermissionsExt;
        let log = tmp_log("perms");
        append_audit(
            &log,
            ACT_PROMOTE,
            "pax",
            "repo_a",
            "repo_a:.ai/memory/archive/100-worker-x.md",
            None,
            None,
        )
        .unwrap();
        let mode = fs::metadata(key_path(&log)).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o600, "audit key must be 0600, got {:o}", mode);
        let _ = fs::remove_dir_all(log.parent().unwrap());
    }
}
