# Candidate: duplication is a hash claim, never a shape claim

Source: harness-smoke duplication-evidence pass, 2026-12-12
(record: ~/workspace/harness-smoke-duplication-20261212/RECORD.md on hatch).

A disposition pass kept a 52.36 GB seat because its model store was
asserted to duplicate models of record; no evidence was assembled
either way. The hash census (27,399 files, sha256, spot-verified
274/274) found the split ran opposite to the assertion's shape:

- The store's originals (four fp16 safetensors shards, 15.23 GB) were
  the estate's ONLY copy — no hash match anywhere on the box. They
  were safe to lose only because they are bit-identical to a public
  upstream snapshot whose hashes the intake gate had pinned.
- The derived artefact (an estate-converted F16 GGUF, 15.24 GB) was
  the duplicated one — twice inside the same tree (file + blob store).
- 98.37% of the tree's bytes were duplicated or trivially
  reproducible; the 1.63% residue (850,812,548 B) was the load-bearing
  part — trained adapters + run receipts forming an adopted resume's
  banked state.

Lesson for every disposition/cleanup lane: never assert or deny
duplication from a tree's shape, name, or class. Hash the big files
first, compute the duplicated fraction with common artefacts classed
separately, and classify the residue completely before any deletion
ruling is requested. The bytes that look most duplicated may be the
only copy; the bytes that look unique may be the reproducible ones.
