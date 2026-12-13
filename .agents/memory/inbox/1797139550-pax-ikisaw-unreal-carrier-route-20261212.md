# Bloch inbox candidate — Unreal (UE5/IoStore) localization carrier route verdict

- origin_lane: ikisaw-localization-20261212
- content_label: nsfw-adjacent (adult title; the candidate itself is tooling-only, SFW text)
- proposer: ikisaw localization lane (subagent), propose-only
- filing note: `memory_propose` on /opt/bloch/bin/bloch 0.5.0 requires a bloch root repo session (`bloch <ROOT> serve`); the lane seat is not a bloch root, so the candidate is handed over as this file for Pax to file.

## Candidate (for the fleet memory / ardor localization tooling)

Localizing a packaged UE5 IoStore title (Zen packages) does NOT need a
general Zen writer. The route that worked end-to-end on Ikisaw
(StoryFramework, TOC v8):

1. Census by framing, not by asset class alone: FString-framed strings
   (int32 −(n+1) prefix, UTF-16LE, NUL) occur at ANY byte alignment —
   alignment-assuming scans miss most of them. LevelSequence dialogue
   uses a second carrier: marker `29 01 34` + unprefixed UTF-16LE text
   terminated by `00 00 1F <32-hex GUID> 00 1F`.
2. Restrict the patch population by PACKAGE CLASS. Framing hits inside
   binary-payload packages (skeletal meshes, materials, textures,
   engine packages) are coincidental byte patterns, and splicing a
   "translation" into one corrupts the package (proven: a 2-char CJK
   misread spliced into /Engine/EngineMaterials/DefaultPostProcessMaterial
   produced a runtime "Bad import index 10/7" assert). Text-bearing
   classes (DataTable, Widget, LevelSequence, Map, Blueprint, Enum,
   DataAsset) are safe carriers.
3. Patch = splice inside Zen exports + fix up the export map
   (SerialSize per export, SerialOffset shifts for later exports).
   Name map untouched. Self-verify by re-parsing.
4. Container rebuild = all-stored blocks (method byte 0), chunks in
   original uncompressed-offset order at 64K alignment, chunk records
   and BLAKE3-20 metas recomputed, directory index and hash-lookup
   table copied verbatim (both are keyed by unchanged chunk ids).
   Verify: TOC re-parse + per-chunk byte-identity against intended
   payloads for ALL chunks (9,673/9,673 on Ikisaw).
5. ardor's loc_* family carried the language side fully (inventory,
   glossary, translations import, coverage, glossary check). The gap
   is the CARRIER side: ardor has no Zen/IoStore census, patch, or
   container tooling — that is the tooling gap this candidate proposes
   for the estate (a fathom-side or ardor-side "zen carrier" rung).
6. Legacy .pak sidecar files: the installed UnrealPak (UE 5.8) writes
   pak version 12, which a UE5.3–5.5-era runtime rejects at mount
   ("Invalid pak file version (12)"). A patch-pak route for ini-level
   changes needs a version-matched writer.
