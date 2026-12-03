//! Signet-backed promoter identity for `memory_promote`
//! (bloch × signet integration, 2026-12-02).
//!
//! The promote hardening (Owner ruling 2026-12-02) hash-binds every
//! candidate and records a per-promotion attestation, but the
//! promoter of record there is a role string (`pax` | `owner`)
//! bound only to the repo's git identity and the server's OS user:
//! the MCP stdio context carries no authenticated principal. This
//! module closes that gap with signet, under a strict separation
//! of concerns:
//!
//! - **signet supplies WHO.** A promotion may be attested by a
//!   `signetatt/1` attestation issued by signetd against a valid
//!   `bloch-promoter` principal certificate (`signetcert/1`,
//!   CA-signed, in-window, act class `promote`). The certificate's
//!   principal and key id become the promoter of record, replacing
//!   the git-identity string for that promotion.
//! - **`decide()` supplies WHETHER.** The lane wall is unchanged:
//!   bloch's own gates run as before, and the attestation request
//!   carries the candidate's true label facts through
//!   `signet_policy::decide()` — the shared pure gate — both here
//!   and again inside signetd before it signs. Signet never
//!   overrides a wall decision; it only names the promoter.
//!
//! Custody: bloch holds **no key material**. It pins the CA public
//! key, presents the caller's certificate bytes to signetd over
//! the local socket, and verifies the returned attestation itself
//! before anything moves. Verification failure at any step refuses
//! the promotion by name and nothing is appended.
//!
//! Posture: when a CA pin is configured, a principal certificate
//! is REQUIRED for every promotion (`principal_cert_missing`).
//! When no pin is configured, promotions run under the legacy
//! git-identity attestation — except that presenting a certificate
//! to an unconfigured server refuses (`signet_not_configured`)
//! rather than silently downgrading. Legacy promotions and all
//! previously recorded stamps stay valid under their original
//! terms; nothing is re-attested retroactively.
//!
//! Owner tap (Owner ruling 2026-12-02 19:20 PT): a per-act Owner
//! tap on top of a valid certificate is required ONLY for
//! promotions that cross the lane wall or reclassify content —
//! the promotion classes that are gated Owner acts under Bloch
//! law. Same-lane, non-reclassifying promotions proceed on
//! certificate + `decide()` alone. The tap rides as a policy
//! switch — `owner_tap_code` in the server configuration, default
//! unset (tap off). When a code is configured, a tap-scoped
//! promotion must present it as the `owner_tap` argument or
//! refuse (`owner_tap_required` / `owner_tap_invalid`); a tap
//! presented for an out-of-scope promotion is not consulted.
//! Scope is carried per promotion in `PromotionFacts` and fails
//! closed: lane movement that cannot be determined from the
//! candidate's own frontmatter is treated as cross-lane. How a
//! tap is issued is the Owner's call, not this module's.

use std::os::unix::net::UnixStream;
use std::path::PathBuf;

use signet_attest::Attestation;
use signet_cert::{CaPublic, Cert};
use signet_format::hex_encode;
use signet_policy::{ContentLabel, Decision, RepoSide};
use signetd::{DaemonRequest, DaemonResponse, PolicyAsk};

use crate::McpRefusal;

/// The principal a promote certificate must name.
pub const PROMOTER_PRINCIPAL: &str = "bloch-promoter";
/// The act class a promote certificate must carry, and the act
/// class presented to `decide()`.
pub const PROMOTE_ACT_CLASS: &str = "promote";
/// Attestation validity window requested from signetd (seconds).
pub const ATTESTATION_TTL_SECS: u64 = 600;

/// Server-side signet configuration: the pinned CA, the signetd
/// socket, and the optional Owner-tap switch. No key material.
#[derive(Debug, Clone)]
pub struct SignetConfig {
    ca_public: CaPublic,
    socket_path: PathBuf,
    owner_tap_code: Option<String>,
}

impl SignetConfig {
    /// Build a configuration from its parts. The CA public key is
    /// hex (64 chars, 32 bytes); a malformed pin is a named error,
    /// never a silent fallback to the legacy path.
    ///
    /// # Errors
    /// Returns the signet refusal string when the hex pin does not
    /// decode to exactly 32 bytes.
    pub fn from_parts(
        ca_public_hex: &str,
        socket_path: PathBuf,
        owner_tap_code: Option<String>,
    ) -> Result<Self, String> {
        let bytes =
            signet_format::hex_decode(ca_public_hex.trim(), 32).map_err(|e| e.to_string())?;
        let array: [u8; 32] = bytes
            .as_slice()
            .try_into()
            .map_err(|_| "field_malformed: CA public key pin is not 32 bytes".to_string())?;
        let ca_public = CaPublic::from_bytes(&array).map_err(|e| e.to_string())?;
        Ok(Self {
            ca_public,
            socket_path,
            owner_tap_code: owner_tap_code.filter(|code| !code.is_empty()),
        })
    }

    /// Build the configuration from the environment:
    /// `BLOCH_SIGNET_CA_PUBLIC_HEX` (unset → signet arm off,
    /// `Ok(None)`), `BLOCH_SIGNETD_SOCKET` (default
    /// `$XDG_RUNTIME_DIR/signetd.sock`, matching signetd's own
    /// default), `BLOCH_SIGNET_OWNER_TAP_CODE` (the Owner-tap
    /// policy switch; unset/empty → tap off).
    ///
    /// # Errors
    /// A configured-but-malformed pin, or a configured pin with no
    /// resolvable socket path, is a named startup error: a broken
    /// signet arm must never degrade silently to legacy identity.
    pub fn from_env() -> Result<Option<Self>, String> {
        let Some(hex) = std::env::var_os("BLOCH_SIGNET_CA_PUBLIC_HEX") else {
            return Ok(None);
        };
        let hex = hex.to_string_lossy().into_owned();
        if hex.trim().is_empty() {
            return Ok(None);
        }
        let socket_path = match std::env::var_os("BLOCH_SIGNETD_SOCKET") {
            Some(path) if !path.is_empty() => PathBuf::from(path),
            _ => {
                let runtime = std::env::var_os("XDG_RUNTIME_DIR").ok_or_else(|| {
                    "signet_not_configured: BLOCH_SIGNET_CA_PUBLIC_HEX is set but neither \
                     BLOCH_SIGNETD_SOCKET nor XDG_RUNTIME_DIR names the signetd socket"
                        .to_string()
                })?;
                PathBuf::from(runtime).join("signetd.sock")
            }
        };
        let tap = std::env::var("BLOCH_SIGNET_OWNER_TAP_CODE").ok();
        Ok(Some(Self::from_parts(&hex, socket_path, tap)?))
    }

    /// The signetd socket this configuration talks to.
    pub fn socket_path(&self) -> &std::path::Path {
        &self.socket_path
    }
}

/// The label facts of one promotion, as presented to `decide()`
/// and to signetd: the candidate's birth origin lane, its
/// effective content label, and the target repo's side — plus
/// the promotion's Owner-tap scope under the 2026-12-02 ruling.
#[derive(Debug, Clone)]
pub struct PromotionFacts {
    /// Candidate's stamped origin lane (`general` | `restricted`).
    pub origin_lane: String,
    /// Candidate's effective content label.
    pub content_label: ContentLabel,
    /// Target repo side under the lane wall.
    pub target: RepoSide,
    /// The promotion moves content across the lane wall: the
    /// candidate's declared origin lane differs from the target
    /// repo's lane — or the origin lane cannot be determined
    /// from the candidate's own frontmatter, which fails closed
    /// to a crossing (the frontmatter parser's fallback to the
    /// target lane must never make indeterminate movement read
    /// as same-lane).
    pub cross_lane: bool,
    /// The promotion reclassifies the candidate's content label:
    /// the promote call declares `reclassify_to`. (An nsfw→sfw
    /// reclassification is the canonical case — a gated Owner
    /// act under Bloch law.)
    pub reclassification: bool,
}

impl PromotionFacts {
    /// Whether this promotion requires the per-act Owner tap
    /// (Owner ruling 2026-12-02): cross-lane promotions and
    /// reclassification promotions only. Every other promotion
    /// proceeds on certificate + `decide()` alone.
    #[must_use]
    pub fn requires_owner_tap(&self) -> bool {
        self.cross_lane || self.reclassification
    }
}

/// A verified signet promotion attestation: everything the
/// promotion record carries so the act stays verifiable offline,
/// forever, from the target file alone.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PromotionAttestation {
    /// Cert principal — the promoter of record (`bloch-promoter`).
    pub principal: String,
    /// Cert key id, hex (16 bytes).
    pub cert_key_id: String,
    /// SHA-256 of the attestation object bytes, hex.
    pub attestation_sha256: String,
    /// The full `signetatt/1` object, hex.
    pub attestation_hex: String,
    /// The `decide()` verdict id the attestation binds.
    pub decide_verdict_id: String,
}

/// Decode hex of any length (certificate and attestation objects
/// are variable-length, unlike signet's fixed-size fields).
///
/// # Errors
/// `principal_cert_malformed` for odd length or non-hex input.
pub fn hex_decode_any(text: &str) -> Result<Vec<u8>, String> {
    let text = text.trim();
    let malformed = || {
        String::from(McpRefusal::PrincipalCertMalformed(
            "principal_cert is not well-formed hex".to_string(),
        ))
    };
    if !text.len().is_multiple_of(2) {
        return Err(malformed());
    }
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(text.len() / 2);
    for i in (0..bytes.len()).step_by(2) {
        let hi = char::from(bytes[i]).to_digit(16).ok_or_else(malformed)?;
        let lo = char::from(bytes[i + 1])
            .to_digit(16)
            .ok_or_else(malformed)?;
        out.push(u8::try_from(hi * 16 + lo).map_err(|_| malformed())?);
    }
    Ok(out)
}

/// Parse a presented principal certificate against the pinned CA
/// and authorize it for a promotion at `now`: signature, window,
/// principal (`bloch-promoter`), act class (`promote`). Every
/// failure is the signet refusal by name (`cert_expired`,
/// `cert_wrong_principal`, `cert_signature_invalid`, ...).
///
/// # Errors
/// The named signet refusal string.
pub fn check_promoter_cert(
    config: &SignetConfig,
    cert_bytes: &[u8],
    now: u64,
) -> Result<Cert, String> {
    let cert = Cert::parse_and_verify(cert_bytes, &config.ca_public).map_err(|e| e.to_string())?;
    cert.authorize(now, PROMOTER_PRINCIPAL, PROMOTE_ACT_CLASS)
        .map_err(|e| e.to_string())?;
    Ok(cert)
}

/// Verify an attestation object returned by signetd against the
/// verified cert, the exact content bytes, the context, and the
/// `decide()` verdict id this server issued. Bloch never trusts
/// the daemon's say-so: the signature, content hash, context, and
/// window are all re-checked here before anything moves.
///
/// # Errors
/// The named signet refusal string, or
/// `attestation_verdict_mismatch` when the attestation binds a
/// verdict other than the one requested.
pub fn verify_returned_attestation(
    cert: &Cert,
    attestation_bytes: &[u8],
    content: &[u8],
    context: &str,
    decide_verdict_id: &str,
    now: u64,
) -> Result<PromotionAttestation, String> {
    let attestation = Attestation::verify(attestation_bytes, cert, content, context, now)
        .map_err(|e| e.to_string())?;
    if attestation.decide_verdict_id() != decide_verdict_id {
        return Err(format!(
            "attestation_verdict_mismatch: attestation binds verdict '{}', this promotion issued '{}'",
            attestation.decide_verdict_id(),
            decide_verdict_id
        ));
    }
    Ok(PromotionAttestation {
        principal: cert.principal().to_string(),
        cert_key_id: hex_encode(cert.key_id()),
        attestation_sha256: crate::content_sha256(attestation_bytes),
        attestation_hex: hex_encode(attestation_bytes),
        decide_verdict_id: decide_verdict_id.to_string(),
    })
}

/// The full signet arm for one promotion, in gate order:
///
/// 1. the presented certificate verifies against the pinned CA
///    and authorizes for `bloch-promoter` / `promote` at `now`;
/// 2. the Owner-tap switch, when configured AND the promotion
///    is tap-scoped (cross-lane or reclassification — see
///    `PromotionFacts::requires_owner_tap`), is satisfied;
/// 3. `signet_policy::decide()` allows the promotion on the
///    candidate's true label facts (WHETHER — signet supplies
///    only WHO);
/// 4. signetd re-verifies the certificate, re-runs `decide()`,
///    logs, and signs a `signetatt/1` over the content bytes;
/// 5. bloch verifies the returned attestation itself.
///
/// # Errors
/// A named refusal at the first failing step; on any error the
/// caller must not move or append anything.
pub fn obtain_promotion_attestation(
    config: &SignetConfig,
    cert_bytes: &[u8],
    content: &[u8],
    context: &str,
    facts: &PromotionFacts,
    owner_tap: Option<&str>,
    now: u64,
) -> Result<PromotionAttestation, String> {
    let cert = check_promoter_cert(config, cert_bytes, now)?;

    // Owner-tap policy switch (default off — see module docs).
    // Ruled scope (Owner, 2026-12-02): the tap binds only
    // promotions that cross the lane wall or reclassify content;
    // a same-lane, non-reclassifying promotion proceeds on the
    // certificate + decide() alone, and a tap presented for one
    // is not consulted.
    if facts.requires_owner_tap() {
        if let Some(expected) = &config.owner_tap_code {
            match owner_tap {
                None => {
                    return Err(String::from(McpRefusal::OwnerTapRequired(
                        "this promotion is cross-lane or a reclassification and requires a per-act Owner tap"
                            .to_string(),
                    )));
                }
                Some(presented) if presented != expected => {
                    return Err(String::from(McpRefusal::OwnerTapInvalid(
                        "the presented Owner tap does not match the configured tap".to_string(),
                    )));
                }
                Some(_) => {}
            }
        }
    }

    // WHETHER: the shared pure gate, on the candidate's true
    // facts. (signetd runs the same gate again before signing.)
    let decision = signet_policy::decide(&signet_policy::Request {
        origin_lane: facts.origin_lane.clone(),
        content_label: facts.content_label,
        target: facts.target,
        act_class: PROMOTE_ACT_CLASS.to_string(),
    });
    if let Decision::Deny { code, .. } = decision {
        return Err(format!(
            "{}: signet-policy decide() denied this promotion",
            code.as_str()
        ));
    }
    let decide_verdict_id = format!("bloch-decide/allow:{}", crate::content_sha256(content));

    let request = DaemonRequest::SignAttestation {
        cert: Some(cert_bytes.to_vec()),
        content: content.to_vec(),
        context: context.to_string(),
        decide_verdict_id: decide_verdict_id.clone(),
        issued_at: now,
        expires_at: now + ATTESTATION_TTL_SECS,
        policy: PolicyAsk {
            origin_lane: facts.origin_lane.clone(),
            content_label: facts.content_label,
            target: facts.target,
            act_class: PROMOTE_ACT_CLASS.to_string(),
        },
    };
    let mut stream = UnixStream::connect(&config.socket_path).map_err(|e| {
        String::from(McpRefusal::SignetdUnreachable(format!(
            "cannot connect to signetd at {}: {e}",
            config.socket_path.display()
        )))
    })?;
    let response = signetd::call(&mut stream, &request).map_err(|e| {
        String::from(McpRefusal::SignetdUnreachable(format!(
            "signetd call over {} failed: {e}",
            config.socket_path.display()
        )))
    })?;
    let attestation_bytes = match response {
        DaemonResponse::Signed(bytes) => bytes,
        DaemonResponse::Refused(code) => {
            return Err(format!(
                "{}: signetd refused the attestation request",
                code.as_str()
            ));
        }
        DaemonResponse::Unwrapped(_) => {
            return Err(
                "signetd_unexpected_response: daemon answered a sign request with an unwrap"
                    .to_string(),
            );
        }
    };
    verify_returned_attestation(
        &cert,
        &attestation_bytes,
        content,
        context,
        &decide_verdict_id,
        now,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use signet_attest::AttestationRequest;
    use signet_cert::{CaKeypair, CertRequest, HolderKey};

    /// Fixed clock for the cert/attestation unit gates.
    const NOW: u64 = 1_800_000_000;

    fn config_for(ca: &CaKeypair) -> SignetConfig {
        SignetConfig::from_parts(
            &hex_encode(ca.public().as_bytes()),
            PathBuf::from("/nonexistent/signetd.sock"),
            None,
        )
        .unwrap()
    }

    fn issue(
        ca: &CaKeypair,
        holder: &HolderKey,
        principal: &str,
        not_before: u64,
        not_after: u64,
    ) -> Vec<u8> {
        Cert::issue(
            ca,
            &CertRequest {
                principal: principal.to_string(),
                holder: holder.verifying_key(),
                not_before,
                not_after,
                act_classes: vec![PROMOTE_ACT_CLASS.to_string()],
            },
        )
        .unwrap()
    }

    fn sign_attestation(
        holder: &HolderKey,
        cert: &Cert,
        content: &[u8],
        verdict: &str,
        expires_at: u64,
    ) -> Vec<u8> {
        Attestation::sign(
            holder,
            cert,
            content,
            &AttestationRequest {
                context: "bloch-promote:repo_a:file.md".to_string(),
                issued_at: NOW - 60,
                expires_at,
                decide_verdict_id: verdict.to_string(),
            },
        )
        .unwrap()
    }

    #[test]
    fn hex_decode_any_round_trips_and_refuses_malformed() {
        assert_eq!(hex_decode_any("00ff10").unwrap(), vec![0x00, 0xff, 0x10]);
        assert_eq!(hex_decode_any("").unwrap(), Vec::<u8>::new());
        for bad in ["0", "zz", "0g"] {
            let err = hex_decode_any(bad).unwrap_err();
            assert!(err.contains("principal_cert_malformed"), "{err}");
        }
    }

    #[test]
    fn valid_promoter_cert_checks_out() {
        let ca = CaKeypair::generate();
        let holder = HolderKey::generate();
        let bytes = issue(&ca, &holder, PROMOTER_PRINCIPAL, NOW - 60, NOW + 3600);
        let cert = check_promoter_cert(&config_for(&ca), &bytes, NOW).unwrap();
        assert_eq!(cert.principal(), PROMOTER_PRINCIPAL);
        assert_eq!(cert.key_id(), &holder.key_id());
    }

    #[test]
    fn expired_cert_refuses_by_name() {
        let ca = CaKeypair::generate();
        let holder = HolderKey::generate();
        let bytes = issue(&ca, &holder, PROMOTER_PRINCIPAL, NOW - 7200, NOW - 3600);
        let err = check_promoter_cert(&config_for(&ca), &bytes, NOW).unwrap_err();
        assert!(err.contains("cert_expired"), "{err}");
    }

    #[test]
    fn foreign_principal_cert_refuses_by_name() {
        let ca = CaKeypair::generate();
        let holder = HolderKey::generate();
        let bytes = issue(&ca, &holder, "phlow-dispatcher", NOW - 60, NOW + 3600);
        let err = check_promoter_cert(&config_for(&ca), &bytes, NOW).unwrap_err();
        assert!(err.contains("cert_wrong_principal"), "{err}");
    }

    #[test]
    fn cert_from_a_foreign_ca_refuses_by_name() {
        let ca = CaKeypair::generate();
        let foreign = CaKeypair::generate();
        let holder = HolderKey::generate();
        let bytes = issue(&foreign, &holder, PROMOTER_PRINCIPAL, NOW - 60, NOW + 3600);
        let err = check_promoter_cert(&config_for(&ca), &bytes, NOW).unwrap_err();
        assert!(err.contains("cert_signature_invalid"), "{err}");
    }

    #[test]
    fn valid_attestation_verifies_and_binds() {
        let ca = CaKeypair::generate();
        let holder = HolderKey::generate();
        let bytes = issue(&ca, &holder, PROMOTER_PRINCIPAL, NOW - 60, NOW + 3600);
        let cert = check_promoter_cert(&config_for(&ca), &bytes, NOW).unwrap();
        let content = b"promoted candidate bytes";
        let att = sign_attestation(&holder, &cert, content, "verdict-1", NOW + 600);
        let verified = verify_returned_attestation(
            &cert,
            &att,
            content,
            "bloch-promote:repo_a:file.md",
            "verdict-1",
            NOW,
        )
        .unwrap();
        assert_eq!(verified.principal, PROMOTER_PRINCIPAL);
        assert_eq!(verified.cert_key_id, hex_encode(&holder.key_id()));
        assert_eq!(verified.attestation_sha256, crate::content_sha256(&att));
        assert_eq!(verified.attestation_hex, hex_encode(&att));
    }

    #[test]
    fn forged_attestation_wrong_key_refuses_by_name() {
        // Positive control: an attestation produced under a
        // DIFFERENT holder's key (the attacker holds their own
        // honestly-issued cert for the same principal) must not
        // verify against the victim cert: the key ids differ and
        // the signature is not the cert holder's.
        let ca = CaKeypair::generate();
        let holder = HolderKey::generate();
        let attacker = HolderKey::generate();
        let bytes = issue(&ca, &holder, PROMOTER_PRINCIPAL, NOW - 60, NOW + 3600);
        let cert = check_promoter_cert(&config_for(&ca), &bytes, NOW).unwrap();
        let attacker_bytes = issue(&ca, &attacker, PROMOTER_PRINCIPAL, NOW - 60, NOW + 3600);
        let attacker_cert = Cert::parse_and_verify(&attacker_bytes, &ca.public()).unwrap();
        let content = b"promoted candidate bytes";
        let forged = sign_attestation(&attacker, &attacker_cert, content, "verdict-1", NOW + 600);
        let err = verify_returned_attestation(
            &cert,
            &forged,
            content,
            "bloch-promote:repo_a:file.md",
            "verdict-1",
            NOW,
        )
        .unwrap_err();
        assert!(err.contains("attestation_signature_invalid"), "{err}");
    }

    #[test]
    fn content_mismatched_attestation_refuses_by_name() {
        // Positive control: an attestation honestly signed over
        // DIFFERENT bytes must not bind this promotion's content.
        let ca = CaKeypair::generate();
        let holder = HolderKey::generate();
        let bytes = issue(&ca, &holder, PROMOTER_PRINCIPAL, NOW - 60, NOW + 3600);
        let cert = check_promoter_cert(&config_for(&ca), &bytes, NOW).unwrap();
        let att = sign_attestation(&holder, &cert, b"other bytes", "verdict-1", NOW + 600);
        let err = verify_returned_attestation(
            &cert,
            &att,
            b"promoted candidate bytes",
            "bloch-promote:repo_a:file.md",
            "verdict-1",
            NOW,
        )
        .unwrap_err();
        assert!(err.contains("attestation_hash_mismatch"), "{err}");
    }

    #[test]
    fn expired_attestation_refuses_by_name() {
        let ca = CaKeypair::generate();
        let holder = HolderKey::generate();
        let bytes = issue(&ca, &holder, PROMOTER_PRINCIPAL, NOW - 60, NOW + 3600);
        let cert = check_promoter_cert(&config_for(&ca), &bytes, NOW).unwrap();
        let content = b"promoted candidate bytes";
        let att = sign_attestation(&holder, &cert, content, "verdict-1", NOW - 1);
        let err = verify_returned_attestation(
            &cert,
            &att,
            content,
            "bloch-promote:repo_a:file.md",
            "verdict-1",
            NOW,
        )
        .unwrap_err();
        assert!(err.contains("attestation_expired"), "{err}");
    }

    #[test]
    fn verdict_mismatched_attestation_refuses_by_name() {
        let ca = CaKeypair::generate();
        let holder = HolderKey::generate();
        let bytes = issue(&ca, &holder, PROMOTER_PRINCIPAL, NOW - 60, NOW + 3600);
        let cert = check_promoter_cert(&config_for(&ca), &bytes, NOW).unwrap();
        let content = b"promoted candidate bytes";
        let att = sign_attestation(&holder, &cert, content, "verdict-other", NOW + 600);
        let err = verify_returned_attestation(
            &cert,
            &att,
            content,
            "bloch-promote:repo_a:file.md",
            "verdict-1",
            NOW,
        )
        .unwrap_err();
        assert!(err.contains("attestation_verdict_mismatch"), "{err}");
    }

    fn config_with_tap(ca: &CaKeypair, code: &str) -> SignetConfig {
        SignetConfig::from_parts(
            &hex_encode(ca.public().as_bytes()),
            PathBuf::from("/nonexistent/signetd.sock"),
            Some(code.to_string()),
        )
        .unwrap()
    }

    fn scoped_facts(cross_lane: bool, reclassification: bool) -> PromotionFacts {
        PromotionFacts {
            origin_lane: "general".to_string(),
            content_label: ContentLabel::Sfw,
            target: RepoSide::General,
            cross_lane,
            reclassification,
        }
    }

    #[test]
    fn owner_tap_scope_truth_table() {
        // Owner ruling 2026-12-02: the tap is required for
        // cross-lane and reclassification promotions only.
        assert!(!scoped_facts(false, false).requires_owner_tap());
        assert!(scoped_facts(true, false).requires_owner_tap());
        assert!(scoped_facts(false, true).requires_owner_tap());
        assert!(scoped_facts(true, true).requires_owner_tap());
    }

    #[test]
    fn tap_scope_gates_before_the_daemon_call() {
        // Positive control at the arm level, tap code configured:
        // a cross-lane promotion with no tap refuses
        // owner_tap_required and a reclassification with a wrong
        // tap refuses owner_tap_invalid — both before decide()
        // and before the (nonexistent) daemon socket is touched —
        // while a same-lane, non-reclassifying promotion on the
        // same configuration passes the tap step entirely (with
        // no tap, and with a wrong one: out of scope, it is not
        // consulted) and fails only at the daemon call.
        let ca = CaKeypair::generate();
        let holder = HolderKey::generate();
        let bytes = issue(&ca, &holder, PROMOTER_PRINCIPAL, NOW - 60, NOW + 3600);
        let config = config_with_tap(&ca, "tap-unit-1");
        let err = obtain_promotion_attestation(
            &config,
            &bytes,
            b"candidate bytes",
            "bloch-promote:repo_a:file.md",
            &scoped_facts(true, false),
            None,
            NOW,
        )
        .unwrap_err();
        assert!(err.contains("owner_tap_required"), "{err}");
        let err = obtain_promotion_attestation(
            &config,
            &bytes,
            b"candidate bytes",
            "bloch-promote:repo_a:file.md",
            &scoped_facts(false, true),
            Some("tap-wrong"),
            NOW,
        )
        .unwrap_err();
        assert!(err.contains("owner_tap_invalid"), "{err}");
        for presented in [None, Some("tap-wrong")] {
            let err = obtain_promotion_attestation(
                &config,
                &bytes,
                b"candidate bytes",
                "bloch-promote:repo_a:file.md",
                &scoped_facts(false, false),
                presented,
                NOW,
            )
            .unwrap_err();
            assert!(err.contains("signetd_unreachable"), "{err}");
        }
    }
}
