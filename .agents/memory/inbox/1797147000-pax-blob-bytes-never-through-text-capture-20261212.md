# Candidate: blob bytes never travel through text-mode capture when byte identity is a gate

Filed by the SCIP held-seven landing lane, 2026-12-12 (record `~/workspace/scip-held-seven-landing-20261212/RECORD.md`).

## Finding

A landing driver that reads file content via a text-mode subprocess capture with `.strip()` (or any whitespace-normalising helper) silently destroys exact trailing bytes — in the instance of record, a recipe `justfile` whose blob ends in a blank line (537 B) was written back as 536 B, producing a landed blob (`892db00f…`) different from the branch blob of record (`4b8ce208…`) in six repos at once. The defect was caught only because the lane's verifier compared landed blob hashes against the branch's; the push itself had already succeeded.

## Proposed rule

When a gate compares blob hashes (or any byte identity), file content moves between git and the working tree ONLY through binary routes: `git cat-file blob <hash>` with stdout redirected to a binary file handle, or `git checkout`/`git show` piped without text processing. Text-mode capture is for line-oriented facts (hashes, refs, name lists), never for payload bytes. A landing driver's read-back blob comparison is what converts this class of defect from silent corruption into a named hold — keep it mandatory and post-push.

## Evidence

- Run 1 pushed six union commits whose `.gitignore` was correct (line-set gates are strip-immune) and whose `justfile` was one byte short in every repo; run 2 cured each with a byte-exact restore commit, hash-verified before commit.
- The batch landing lane's two candidates of the same evening (lineage-bound commits; hand-transcribed hashes) are siblings: all three are cases where the transport between record, driver, and tree — not the content — was the defect surface.
