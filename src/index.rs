//! Persistent incremental chunk index (memory-index × bloch B2).
//!
//! The DESIGN's layer (b) — "the search index" — landed as
//! bloch's own native store (engine decision #1 in the build
//! record: no DuckDB, no rusqlite). The memory files behind
//! `memory_search` are chunked by heading with line-range
//! provenance; a files ledger keyed by content SHA-256 makes
//! chunk construction incremental across restarts: an unchanged
//! file reuses its recorded chunk boundaries, only changed
//! files are re-chunked (per-file transactions), and the ledger
//! lives under `~/.local/share/bloch/` written atomically by the
//! one writer (this process).
//!
//! The canonical dump is the determinism contract: chunks in a
//! total order, one line each, content-hash ids — two
//! independent rebuilds over identical input produce identical
//! dump bytes, gated in the battery.
//!
//! Match semantics stay the surface's own: query tokens are
//! substrings (see `text_matches` in server.rs), so ranking
//! counts substring occurrences per chunk rather than consulting
//! a token-postings table that would silently change what
//! matches. Generated map artefacts (`bloch-last.json`,
//! `bloch-summary.md`) are never chunked (plan rule #13).

use std::collections::HashMap;
use std::path::PathBuf;

use sha2::{Digest, Sha256};

use crate::server::MemoryEntry;

/// Soft cap: a chunk is flushed at the next line boundary once
/// it holds at least this many chars.
pub const CHUNK_SOFT_CHARS: usize = 1_200;
/// Hard cap: no chunk exceeds this many chars; an over-long
/// single line is split at char boundaries.
pub const CHUNK_HARD_CHARS: usize = 3_600;

/// File names excluded from chunking wherever they appear:
/// generated fleet-map artefacts, not memory.
const EXCLUDED_NAMES: [&str; 2] = ["bloch-last.json", "bloch-summary.md"];

/// One chunk of one memory file.
#[derive(Debug, Clone, PartialEq)]
pub struct Chunk {
    /// Content-hash id (hex SHA-256 of the chunk text).
    pub id: String,
    /// Owning entry id (`<repo>:<rel path>`).
    pub entry_id: String,
    /// Owning repo name.
    pub repo: String,
    /// Path relative to the repo root.
    pub rel: String,
    /// Heading the chunk sits under (empty before any heading).
    pub heading: String,
    /// First line (1-based, inclusive).
    pub start_line: usize,
    /// Last line (1-based, inclusive).
    pub end_line: usize,
    /// Byte range of the chunk within the entry text.
    pub start_byte: usize,
    /// Byte end (exclusive) within the entry text.
    pub end_byte: usize,
    /// Chunk text (the entry text slice, trailing newline cut).
    pub text: String,
}

/// The chunk index over a fleet's memory entries, plus the
/// bookkeeping `memory_status` reports.
#[derive(Debug, Clone)]
pub struct ChunkIndex {
    /// All chunks, in entry order then file order.
    pub chunks: Vec<Chunk>,
    /// Entry id → chunk positions in `chunks`.
    by_entry: HashMap<String, Vec<usize>>,
    /// Files re-chunked by the last build (the incrementality
    /// receipt: 0 on an unchanged fleet with a warm store).
    pub rebuilt_files: usize,
    /// Files whose recorded chunks were reused from the ledger.
    pub reused_files: usize,
    /// Where the ledger was written, when a store dir resolved.
    pub store_path: Option<PathBuf>,
}

/// SHA-256 hex of bytes.
pub fn sha256_hex(bytes: &[u8]) -> String {
    let mut h = Sha256::new();
    h.update(bytes);
    let digest = h.finalize();
    let mut out = String::with_capacity(64);
    for b in digest {
        out.push_str(&format!("{b:02x}"));
    }
    out
}

/// True for generated map artefacts, by file name.
fn excluded(rel: &str) -> bool {
    let name = rel.rsplit('/').next().unwrap_or(rel);
    EXCLUDED_NAMES.contains(&name)
}

/// Chunk one entry's text. Deterministic: same text → same
/// chunks, byte for byte.
pub fn chunk_text(entry_id: &str, repo: &str, rel: &str, text: &str) -> Vec<Chunk> {
    let mut out: Vec<Chunk> = Vec::new();
    let mut heading = String::new();
    // Current accumulation: (start_byte, end_byte, start_line,
    // end_line, heading at chunk start).
    let mut cur: Option<(usize, usize, usize, usize, String)> = None;
    let mut cur_chars = 0usize;

    let flush = |cur: &mut Option<(usize, usize, usize, usize, String)>,
                 cur_chars: &mut usize,
                 out: &mut Vec<Chunk>| {
        if let Some((sb, eb, sl, el, hd)) = cur.take() {
            let slice = text[sb..eb].trim_end_matches('\n');
            if !slice.trim().is_empty() {
                out.push(Chunk {
                    id: sha256_hex(slice.as_bytes()),
                    entry_id: entry_id.to_string(),
                    repo: repo.to_string(),
                    rel: rel.to_string(),
                    heading: hd,
                    start_line: sl,
                    end_line: el,
                    start_byte: sb,
                    end_byte: sb + slice.len(),
                    text: slice.to_string(),
                });
            }
        }
        *cur_chars = 0;
    };

    let mut byte = 0usize;
    for (i, raw_line) in text.split_inclusive('\n').enumerate() {
        let line_no = i + 1;
        let line = raw_line.trim_end_matches('\n');
        let line_bytes = raw_line.len();
        let trimmed = line.trim_start();
        if trimmed.starts_with('#') {
            // A heading opens a new chunk (when one is open).
            flush(&mut cur, &mut cur_chars, &mut out);
            heading = trimmed.trim_start_matches('#').trim().to_string();
        } else if cur.is_some() && cur_chars >= CHUNK_SOFT_CHARS {
            flush(&mut cur, &mut cur_chars, &mut out);
        }
        if line.len() > CHUNK_HARD_CHARS {
            // Over-long single line: hard-split at char
            // boundaries, one chunk per segment.
            flush(&mut cur, &mut cur_chars, &mut out);
            let mut seg_start = 0usize;
            let mut seg_chars = 0usize;
            for (ci, _) in line.char_indices() {
                if seg_chars == CHUNK_HARD_CHARS {
                    let seg = &line[seg_start..ci];
                    if !seg.trim().is_empty() {
                        out.push(Chunk {
                            id: sha256_hex(seg.as_bytes()),
                            entry_id: entry_id.to_string(),
                            repo: repo.to_string(),
                            rel: rel.to_string(),
                            heading: heading.clone(),
                            start_line: line_no,
                            end_line: line_no,
                            start_byte: byte + seg_start,
                            end_byte: byte + ci,
                            text: seg.to_string(),
                        });
                    }
                    seg_start = ci;
                    seg_chars = 0;
                }
                seg_chars += 1;
            }
            let seg = &line[seg_start..];
            if !seg.trim().is_empty() {
                out.push(Chunk {
                    id: sha256_hex(seg.as_bytes()),
                    entry_id: entry_id.to_string(),
                    repo: repo.to_string(),
                    rel: rel.to_string(),
                    heading: heading.clone(),
                    start_line: line_no,
                    end_line: line_no,
                    start_byte: byte + seg_start,
                    end_byte: byte + line.len(),
                    text: seg.to_string(),
                });
            }
        } else {
            match &mut cur {
                Some(c) => {
                    c.1 = byte + line_bytes;
                    c.3 = line_no;
                }
                None => {
                    cur = Some((byte, byte + line_bytes, line_no, line_no, heading.clone()));
                }
            }
            cur_chars += line.chars().count();
        }
        byte += line_bytes;
    }
    flush(&mut cur, &mut cur_chars, &mut out);
    out
}

/// Score a chunk against query tokens under the surface's
/// substring semantics: every token must occur, the score is
/// the total occurrence count. `None` = the chunk does not
/// match.
pub fn chunk_score(chunk_lc: &str, tokens: &[String]) -> Option<u32> {
    let mut total = 0u32;
    for t in tokens {
        let n = chunk_lc.matches(t.as_str()).count();
        if n == 0 {
            return None;
        }
        total += n as u32;
    }
    Some(total)
}

/// One file's ledger record: content hash + chunk boundaries.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
struct LedgerChunk {
    id: String,
    start_byte: usize,
    end_byte: usize,
    start_line: usize,
    end_line: usize,
    heading: String,
}

/// Ledger JSON document (the persistent store).
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
struct Ledger {
    version: u32,
    files: HashMap<String, LedgerFile>,
}

/// One file's ledger entry.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
struct LedgerFile {
    sha256: String,
    chunks: Vec<LedgerChunk>,
}

/// Resolve the default store dir: `$BLOCH_INDEX_DIR`, else
/// `~/.local/share/bloch/index`.
pub fn default_store_dir() -> Option<PathBuf> {
    if let Some(d) = std::env::var_os("BLOCH_INDEX_DIR") {
        return Some(PathBuf::from(d));
    }
    let home = std::env::var_os("HOME")?;
    Some(
        PathBuf::from(home)
            .join(".local")
            .join("share")
            .join("bloch")
            .join("index"),
    )
}

/// Store file name for a fleet: hash of the sorted root paths,
/// so two fleets never share a ledger.
fn store_file_name(roots: &[PathBuf]) -> String {
    let mut paths: Vec<String> = roots
        .iter()
        .map(|r| r.to_string_lossy().to_string())
        .collect();
    paths.sort();
    let key = sha256_hex(paths.join("\n").as_bytes());
    format!("index-{}.json", &key[..16])
}

impl ChunkIndex {
    /// Build (or reconcile) the index over `entries`. When a
    /// store dir is given, the ledger is read first: files whose
    /// content hash is unchanged reuse their recorded chunk
    /// boundaries (re-sliced from the current entry text, which
    /// is byte-identical by the hash), changed files are
    /// re-chunked, vanished files drop out. The reconciled
    /// ledger is written back atomically. Store failures never
    /// fail the build — the index degrades to in-memory.
    pub fn build(
        entries: &[MemoryEntry],
        roots: &[PathBuf],
        store_dir: Option<PathBuf>,
    ) -> ChunkIndex {
        let store_path = store_dir.as_ref().map(|d| d.join(store_file_name(roots)));
        let prior: HashMap<String, LedgerFile> = store_path
            .as_ref()
            .and_then(|p| std::fs::read_to_string(p).ok())
            .and_then(|text| serde_json::from_str::<Ledger>(&text).ok())
            .filter(|l| l.version == 1)
            .map(|l| l.files)
            .unwrap_or_default();

        let mut chunks: Vec<Chunk> = Vec::new();
        let mut by_entry: HashMap<String, Vec<usize>> = HashMap::new();
        let mut files: HashMap<String, LedgerFile> = HashMap::new();
        let mut rebuilt_files = 0usize;
        let mut reused_files = 0usize;

        for e in entries {
            if excluded(&e.rel) {
                continue;
            }
            let sha = sha256_hex(e.text.as_bytes());
            let file_chunks: Vec<Chunk> = match prior.get(&e.id) {
                Some(rec) if rec.sha256 == sha => {
                    reused_files += 1;
                    rec.chunks
                        .iter()
                        .map(|lc| Chunk {
                            id: lc.id.clone(),
                            entry_id: e.id.clone(),
                            repo: e.repo.clone(),
                            rel: e.rel.clone(),
                            heading: lc.heading.clone(),
                            start_line: lc.start_line,
                            end_line: lc.end_line,
                            start_byte: lc.start_byte,
                            end_byte: lc.end_byte,
                            text: e.text[lc.start_byte..lc.end_byte].to_string(),
                        })
                        .collect()
                }
                _ => {
                    rebuilt_files += 1;
                    chunk_text(&e.id, &e.repo, &e.rel, &e.text)
                }
            };
            files.insert(
                e.id.clone(),
                LedgerFile {
                    sha256: sha,
                    chunks: file_chunks
                        .iter()
                        .map(|c| LedgerChunk {
                            id: c.id.clone(),
                            start_byte: c.start_byte,
                            end_byte: c.end_byte,
                            start_line: c.start_line,
                            end_line: c.end_line,
                            heading: c.heading.clone(),
                        })
                        .collect(),
                },
            );
            let idxs: Vec<usize> = file_chunks
                .iter()
                .map(|c| {
                    chunks.push(c.clone());
                    chunks.len() - 1
                })
                .collect();
            by_entry.insert(e.id.clone(), idxs);
        }

        // Persist the reconciled ledger (best-effort, atomic).
        let mut written = false;
        if let (Some(dir), Some(path)) = (&store_dir, &store_path) {
            if std::fs::create_dir_all(dir).is_ok() {
                let doc = Ledger {
                    version: 1,
                    files: files.clone(),
                };
                if let Ok(text) = serde_json::to_string(&doc) {
                    let tmp = path.with_extension("json.tmp");
                    if std::fs::write(&tmp, text).is_ok() {
                        written = std::fs::rename(&tmp, path).is_ok();
                    }
                }
            }
        }

        ChunkIndex {
            chunks,
            by_entry,
            rebuilt_files,
            reused_files,
            store_path: if written { store_path } else { None },
        }
    }

    /// The best-matching chunk of one entry for `tokens`
    /// (highest score; earliest chunk wins ties).
    pub fn best_chunk(&self, entry_id: &str, tokens: &[String]) -> Option<(u32, &Chunk)> {
        let idxs = self.by_entry.get(entry_id)?;
        let mut best: Option<(u32, &Chunk)> = None;
        for &i in idxs {
            let c = &self.chunks[i];
            let lc = c.text.to_ascii_lowercase();
            if let Some(score) = chunk_score(&lc, tokens) {
                if best.map(|(b, _)| score > b).unwrap_or(true) {
                    best = Some((score, c));
                }
            }
        }
        best
    }

    /// Files currently in the ledger (chunked entries).
    pub fn file_count(&self) -> usize {
        self.by_entry.len()
    }

    /// The canonical dump: chunks in total order, one line
    /// each. The determinism contract of record.
    pub fn canonical_dump(&self) -> String {
        let mut sorted: Vec<&Chunk> = self.chunks.iter().collect();
        sorted.sort_by(|a, b| {
            (&a.repo, &a.rel, a.start_line, &a.id).cmp(&(&b.repo, &b.rel, b.start_line, &b.id))
        });
        let mut out = String::new();
        for c in sorted {
            out.push_str(&format!(
                "{}\t{}\tL{}-L{}\t{}\t{}\t{}\n",
                c.repo,
                c.rel,
                c.start_line,
                c.end_line,
                c.id,
                escape(&c.heading),
                escape(&c.text),
            ));
        }
        out
    }

    /// SHA-256 of the canonical dump.
    pub fn dump_hash(&self) -> String {
        sha256_hex(self.canonical_dump().as_bytes())
    }
}

/// Escape a field for the canonical dump (one line per chunk).
fn escape(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('\t', "\\t")
        .replace('\n', "\\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(id: &str, rel: &str, text: &str) -> MemoryEntry {
        MemoryEntry {
            id: id.to_string(),
            label: crate::roadmap::LabelStamp {
                content_label: crate::roadmap::ContentLabel::Sfw,
                evidence: String::new(),
                origin_lane: crate::roadmap::Lane::General,
            },
            rel: rel.to_string(),
            repo: "repo".to_string(),
            scope: crate::roadmap::Scope::RepoTask,
            state: "promoted".to_string(),
            subject: String::new(),
            superseded_by: None,
            text: text.to_string(),
            title: "t".to_string(),
        }
    }

    #[test]
    fn chunking_is_heading_aware_with_line_provenance() {
        let text = "# Alpha\nfirst body\n## Beta\nsecond body\nmore\n";
        let chunks = chunk_text("repo:f.md", "repo", "f.md", text);
        assert_eq!(chunks.len(), 2);
        assert_eq!(chunks[0].heading, "Alpha");
        assert_eq!((chunks[0].start_line, chunks[0].end_line), (1, 2));
        assert_eq!(chunks[1].heading, "Beta");
        assert_eq!((chunks[1].start_line, chunks[1].end_line), (3, 5));
        // Chunk text round-trips through the recorded byte range.
        assert_eq!(
            &text[chunks[1].start_byte..chunks[1].end_byte],
            chunks[1].text
        );
    }

    #[test]
    fn chunking_caps_and_determinism() {
        let mut text = String::from("# H\n");
        for i in 0..200 {
            text.push_str(&format!("line {i} with some body text to fill space\n"));
        }
        let a = chunk_text("repo:f.md", "repo", "f.md", &text);
        let b = chunk_text("repo:f.md", "repo", "f.md", &text);
        assert_eq!(a, b, "chunking must be deterministic");
        assert!(a.len() > 1);
        for c in &a {
            assert!(
                c.text.chars().count() <= CHUNK_HARD_CHARS + 64,
                "chunk over hard cap"
            );
        }
        // An over-long single line is hard-split.
        let long = format!("# H\n{}\n", "x".repeat(8000));
        let chunks = chunk_text("repo:f.md", "repo", "f.md", &long);
        assert!(chunks.len() >= 3, "got {}", chunks.len());
        assert!(chunks
            .iter()
            .all(|c| c.text.chars().count() <= CHUNK_HARD_CHARS));
    }

    #[test]
    fn score_requires_every_token() {
        let toks = vec!["sprocket".to_string(), "widget".to_string()];
        assert_eq!(chunk_score("the widget sprocket works", &toks), Some(2));
        assert_eq!(chunk_score("sprockets everywhere", &toks), None);
        // Substring semantics: sprocket matches sprockets.
        assert_eq!(chunk_score("widget sprockets", &toks), Some(2));
    }

    #[test]
    fn ledger_reuse_and_single_file_rebuild() {
        let dir = std::env::temp_dir().join(format!("bloch-index-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let e1 = entry("repo:a.md", "a.md", "# A\nalpha body\n");
        let e2 = entry("repo:b.md", "b.md", "# B\nbeta body\n");
        let roots = vec![PathBuf::from("/fleet/repo")];
        let first = ChunkIndex::build(&[e1.clone(), e2.clone()], &roots, Some(dir.clone()));
        assert_eq!(first.rebuilt_files, 2);
        assert!(first.store_path.is_some());
        // Warm store, unchanged fleet: nothing re-chunked.
        let second = ChunkIndex::build(&[e1.clone(), e2.clone()], &roots, Some(dir.clone()));
        assert_eq!(second.rebuilt_files, 0);
        assert_eq!(second.reused_files, 2);
        assert_eq!(first.canonical_dump(), second.canonical_dump());
        // One file changes: exactly one rebuild, dump moves.
        let e2b = entry("repo:b.md", "b.md", "# B\nbeta body changed\n");
        let third = ChunkIndex::build(&[e1, e2b], &roots, Some(dir.clone()));
        assert_eq!(third.rebuilt_files, 1);
        assert_ne!(first.dump_hash(), third.dump_hash());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn generated_map_artefacts_are_excluded() {
        let e = entry("repo:bloch-summary.md", "bloch-summary.md", "# Map\nbody\n");
        let idx = ChunkIndex::build(&[e], &[PathBuf::from("/fleet/repo")], None);
        assert_eq!(idx.file_count(), 0);
        assert!(idx.chunks.is_empty());
    }
}
