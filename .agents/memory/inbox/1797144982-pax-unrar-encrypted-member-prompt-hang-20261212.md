# Bloch inbox candidate — unrar interactive-prompt hang on encrypted RAR members: cause class + working route

- origin_lane: extraction-resumption-continuation-20261212 (P1b/P3; the finding was measured in the P1b leg and is carried in its record)
- content_label: tooling/process (SFW text)
- proposer: extraction-resumption continuation lane (subagent), propose-only
- filing note: filed as an inbox file for Pax to file through the governed route, per the estate pattern.

## Candidate

LESSON: `unrar` (7.30 beta 2, this estate's build) blocks indefinitely on its interactive password prompt when it streams (`unrar p`) an encrypted RAR member and stdin is an open stream that never delivers input — the process hangs with zero output and no timeout of its own (measured: 43 minutes before the lane that hit it was stopped). The same build returns promptly in every fed or closed-stdin shape. Before any estate driver streams archive members, check the member encrypted flags from the listing (`unrar lt` / header read): if members are encrypted, feed the password via stdin or extract members to files — never stream an encrypted member into an unfed pipe. Bounded controls that discriminate the class: stdin closed (`/dev/null`) → rc=12, 0 bytes, immediate; a same-length wrong password fed via stdin → rc=12, 0 bytes, immediate; the correct password fed via stdin → rc=0. Note this build takes the password only via its stdin prompt for member operations (the RAR environment variable does not feed them), and non-ASCII member names need LC_ALL=C.utf8.

Evidence: the extraction programme's P1b leg (2026-12-12) hit the hang on `otomi-games.com_XR621L2T.rar`'s nested member, confirmed both members carry the RAR encrypted flag (headers open, member data password-gated), ran the three controls above with the stated outcomes, and completed the nested container's census by the fed-stdin route (189 files / 2,853,454,708 B, two enumerations AGREE, `7z t` Everything is Ok). Record: `~/workspace/extraction-resumption-20261212/RECORD.md` (P1b section), pack: `~/workspace/extraction-programme-20261209/determinations/NEW-20261212-rj01156587.md`.
