//! Truth layer (agent-memory harvest, step 2): Markdown files in a
//! git-backed tree as the governed memory truth, with the SQLite
//! database demoted to a rebuildable index.
//!
//! The mechanisms are clean-room adaptations of behaviour measured in
//! the agent-memory trial (hatch
//! `~/workspace/agent-memory-census-20261217/TRIAL-RECORD.md`,
//! dispositions A1, A2, A4, A6 and the beads atomic claim): file truth
//! with a rebuildable index (bar 5), supersede-not-delete versioning
//! (bar 1), a claim-once mailbox, and a standing export readable with
//! stock tools and no bloch binary (bar 7).
//!
//! # Layout
//!
//! ```text
//! truth/
//!   .git/                    checkpoints (git init on open when absent)
//!   entries/<entry-id>/v0001.md, v0002.md, ...
//!   mailbox/pending/<item-id>.md
//!   mailbox/claimed/<item-id>.md
//!   index.sqlite             rebuildable index (derived, never truth)
//!   MANIFEST.sha256          standing manifest of the truth files
//! ```
//!
//! # Entry format
//!
//! Each version is one Markdown file: a bounded frontmatter block
//! (`bloch_truth: 1`, `id`, `version`, `supersedes`, `author`,
//! `content_label`, `created_unix`, `content_sha256` — the SHA-256 of
//! the body bytes), then the body byte-exact. Version files are
//! immutable once written; a correction is a new version file. The
//! current version is the highest present; the chain walks the
//! `supersedes` links and verifies every recorded body hash.
//!
//! # Rebuild contract
//!
//! The index may hold only values derivable from the entry files by
//! parsing them, plus its own schema version. It is never the sole
//! holder of any entry body, chain link, label, author, or mailbox
//! state. [`TruthStore::reindex`] deletes the index and recreates it
//! from the files alone. The index's content manifest
//! ([`TruthStore::index_manifest`]) is a canonical dump of its rows,
//! hashed; byte-identical manifests are identical logical content
//! (SQLite file bytes are never compared — page layout is not content).
//!
//! # Concurrency
//!
//! Version and mailbox files are published by hard-linking a staged
//! temp file onto the target name, which fails when the name is taken:
//! a racing writer receives an explicit conflict error, never a silent
//! overwrite. A mailbox claim is a single atomic rename of the pending
//! file, so exactly one claimant can win a given item.
//!
//! # Git
//!
//! Files are truth; git is the checkpoint layer. [`TruthStore::checkpoint`]
//! is an explicit verb (the CLI verbs call it after each mutation): it
//! refreshes `MANIFEST.sha256` and commits the truth files. A failed
//! checkpoint is a typed error from `checkpoint` and never a lost
//! write. The index is git-ignored (it is derived).

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use rusqlite::Connection;

use crate::editrecord::validate_id;
use crate::{content_sha256, ContentLabel};

/// On-disk format version, stamped in every frontmatter block and in
/// the index's meta table.
pub const TRUTH_FORMAT_VERSION: u32 = 1;

/// Maximum entry or mailbox body size, in bytes (the server's
/// ENTRY_TEXT_MAX idiom).
pub const BODY_MAX_BYTES: usize = 1_000_000;

/// Maximum versions of one entry.
pub const VERSIONS_PER_ENTRY_MAX: u32 = 1_000;

/// Maximum entries in one truth store (the editrecord RECORDS_MAX idiom).
pub const ENTRIES_MAX: usize = 10_000;

/// Maximum mailbox items (pending + claimed) in one truth store.
pub const MAILBOX_ITEMS_MAX: usize = 10_000;

/// Maximum length of a frontmatter string field (author, from, to,
/// claimant), in characters.
pub const FIELD_MAX_CHARS: usize = 256;

/// Maximum frontmatter block size, in bytes.
pub const FRONTMATTER_MAX_BYTES: usize = 4_096;

/// Maximum whole-file size read back, in bytes (frontmatter + body +
/// slack over the body bound).
pub const FILE_READ_MAX_BYTES: u64 = 2 * 1024 * 1024;

/// Maximum files copied by one export.
pub const EXPORT_FILES_MAX: usize = 200_000;

const INDEX_FILE: &str = "index.sqlite";
const MANIFEST_FILE: &str = "MANIFEST.sha256";
const GITIGNORE_TEXT: &str =
    "index.sqlite\nindex.sqlite-journal\nindex.sqlite-wal\n*.tmp\n*.tmp-*\n";

/// Parsed frontmatter: ordered key/value pairs.
type FrontmatterPairs = Vec<(String, String)>;

fn invalid(detail: &str) -> String {
    format!("invalid_truth: {detail}")
}

fn corrupt(detail: &str) -> String {
    format!("corrupt_truth: {detail}")
}

fn not_found(detail: &str) -> String {
    format!("truth_not_found: {detail}")
}

fn io_err(context: &str, e: &std::io::Error) -> String {
    format!("truth_io: {context}: {e}")
}

/// Fields for creating an entry's first version.
#[derive(Debug, Clone, PartialEq)]
pub struct EntryInput {
    /// Entry id (editrecord slug rules).
    pub id: String,
    /// Origin string, recorded as data in the frontmatter.
    pub author: String,
    /// Content label governing visibility.
    pub content_label: ContentLabel,
    /// Body text, stored byte-exact.
    pub body: String,
    /// Creation time, unix seconds (explicit so fixtures are
    /// deterministic; the CLI fills the current time when omitted).
    pub created_unix: i64,
}

/// The frontmatter of one entry version — everything the index holds.
#[derive(Debug, Clone, PartialEq)]
pub struct EntryHead {
    /// Entry id.
    pub id: String,
    /// Version number, 1-based.
    pub version: u32,
    /// Previous version, or None for version 1.
    pub supersedes: Option<u32>,
    /// Origin string recorded at write time.
    pub author: String,
    /// Content label (carried forward across supersessions).
    pub content_label: ContentLabel,
    /// Creation time, unix seconds.
    pub created_unix: i64,
    /// SHA-256 of the body bytes, hex.
    pub content_sha256: String,
}

/// One entry version: frontmatter plus body.
#[derive(Debug, Clone, PartialEq)]
pub struct Entry {
    /// The version's frontmatter.
    pub head: EntryHead,
    /// The body, byte-exact as stored.
    pub body: String,
}

/// Fields for posting a mailbox item.
#[derive(Debug, Clone, PartialEq)]
pub struct MailItemInput {
    /// Item id (editrecord slug rules).
    pub id: String,
    /// Sender string, recorded as data.
    pub from: String,
    /// Addressee string, recorded as data.
    pub to: String,
    /// Body text, stored byte-exact.
    pub body: String,
    /// Creation time, unix seconds.
    pub created_unix: i64,
}

/// One mailbox item; claim fields are set once claimed.
#[derive(Debug, Clone, PartialEq)]
pub struct MailItem {
    /// Item id.
    pub id: String,
    /// Sender string.
    pub from: String,
    /// Addressee string.
    pub to: String,
    /// Creation time, unix seconds.
    pub created_unix: i64,
    /// SHA-256 of the body bytes, hex.
    pub content_sha256: String,
    /// The body, byte-exact as stored.
    pub body: String,
    /// Claimant string, once claimed.
    pub claimed_by: Option<String>,
    /// Claim time, unix seconds, once claimed.
    pub claimed_unix: Option<i64>,
}

/// What an export wrote.
#[derive(Debug, Clone, PartialEq)]
pub struct ExportReceipt {
    /// Number of files copied into the export.
    pub files: usize,
    /// SHA-256 of the export's MANIFEST.sha256 content, hex.
    pub manifest_sha256: String,
}

/// Validate a frontmatter string field: bounded, single-line (a
/// newline would break the frontmatter framing).
fn validate_field(name: &str, value: &str) -> Result<(), String> {
    if value.is_empty() || value.chars().count() > FIELD_MAX_CHARS {
        return Err(invalid(&format!(
            "{name} must be 1..={FIELD_MAX_CHARS} characters"
        )));
    }
    if value.contains('\n') || value.contains('\r') {
        return Err(invalid(&format!("{name} must be a single line")));
    }
    Ok(())
}

fn validate_body(body: &str) -> Result<(), String> {
    if body.len() > BODY_MAX_BYTES {
        return Err(invalid(&format!(
            "body is {} bytes, over the {BODY_MAX_BYTES}-byte bound",
            body.len()
        )));
    }
    Ok(())
}

fn validate_created(created_unix: i64) -> Result<(), String> {
    if created_unix < 0 {
        return Err(invalid("created_unix must be >= 0"));
    }
    Ok(())
}

/// Render one entry version file (frontmatter + body, byte-exact).
fn render_entry(head: &EntryHead, body: &str) -> String {
    let supersedes = match head.supersedes {
        Some(n) => n.to_string(),
        None => String::from("none"),
    };
    format!(
        "---\nbloch_truth: 1\nid: {}\nversion: {}\nsupersedes: {}\nauthor: {}\ncontent_label: {}\ncreated_unix: {}\ncontent_sha256: {}\n---\n{}",
        head.id,
        head.version,
        supersedes,
        head.author,
        head.content_label.as_str(),
        head.created_unix,
        head.content_sha256,
        body
    )
}

/// Render one mailbox item file.
fn render_mail(item: &MailItem) -> String {
    let mut out = format!(
        "---\nbloch_truth_mail: 1\nid: {}\nfrom: {}\nto: {}\ncreated_unix: {}\ncontent_sha256: {}\n",
        item.id, item.from, item.to, item.created_unix, item.content_sha256
    );
    if let (Some(by), Some(at)) = (&item.claimed_by, item.claimed_unix) {
        out.push_str(&format!("claimed_by: {by}\nclaimed_unix: {at}\n"));
    }
    out.push_str("---\n");
    out.push_str(&item.body);
    out
}

/// Split a stored file into its frontmatter pairs and body. The
/// frontmatter is a bounded run of `key: value` lines between `---`
/// fences; the body is everything after the closing fence, byte-exact.
fn split_frontmatter(text: &str) -> Result<(FrontmatterPairs, &str), String> {
    let rest = text
        .strip_prefix("---\n")
        .ok_or_else(|| corrupt("file does not start with a frontmatter fence"))?;
    let close = rest
        .find("\n---\n")
        .ok_or_else(|| corrupt("frontmatter fence is not closed"))?;
    let front = &rest[..close];
    if front.len() > FRONTMATTER_MAX_BYTES {
        return Err(corrupt(&format!(
            "frontmatter is {} bytes, over the {FRONTMATTER_MAX_BYTES}-byte bound",
            front.len()
        )));
    }
    let body = &rest[close + 5..];
    let mut pairs: Vec<(String, String)> = Vec::new();
    for line in front.lines() {
        let (key, value) = line
            .split_once(": ")
            .ok_or_else(|| corrupt(&format!("frontmatter line '{line}' is not 'key: value'")))?;
        if pairs.len() >= 16 {
            return Err(corrupt("frontmatter holds more than 16 fields"));
        }
        pairs.push((key.to_string(), value.to_string()));
    }
    Ok((pairs, body))
}

fn field<'a>(pairs: &'a [(String, String)], key: &str) -> Result<&'a str, String> {
    pairs
        .iter()
        .find(|(k, _)| k == key)
        .map(|(_, v)| v.as_str())
        .ok_or_else(|| corrupt(&format!("frontmatter is missing '{key}'")))
}

fn field_opt<'a>(pairs: &'a [(String, String)], key: &str) -> Option<&'a str> {
    pairs
        .iter()
        .find(|(k, _)| k == key)
        .map(|(_, v)| v.as_str())
}

fn parse_u32(pairs: &[(String, String)], key: &str) -> Result<u32, String> {
    field(pairs, key)?
        .parse::<u32>()
        .map_err(|_| corrupt(&format!("frontmatter '{key}' is not a u32")))
}

fn parse_i64(pairs: &[(String, String)], key: &str) -> Result<i64, String> {
    field(pairs, key)?
        .parse::<i64>()
        .map_err(|_| corrupt(&format!("frontmatter '{key}' is not an i64")))
}

/// Read one stored file with the size bound enforced before reading.
fn read_file_bounded(path: &Path) -> Result<String, String> {
    let meta = fs::metadata(path).map_err(|e| io_err(&format!("stat {}", path.display()), &e))?;
    if meta.len() > FILE_READ_MAX_BYTES {
        return Err(corrupt(&format!(
            "{} is {} bytes, over the {FILE_READ_MAX_BYTES}-byte bound",
            path.display(),
            meta.len()
        )));
    }
    fs::read_to_string(path).map_err(|e| io_err(&format!("read {}", path.display()), &e))
}

/// Parse and hash-verify one entry version file.
fn parse_entry(text: &str, path: &Path) -> Result<Entry, String> {
    let (pairs, body) = split_frontmatter(text)?;
    if field(&pairs, "bloch_truth")? != TRUTH_FORMAT_VERSION.to_string() {
        return Err(corrupt(&format!(
            "{}: unsupported bloch_truth format",
            path.display()
        )));
    }
    let sha = field(&pairs, "content_sha256")?.to_string();
    if content_sha256(body.as_bytes()) != sha {
        return Err(corrupt(&format!(
            "{}: body hash does not match its frontmatter",
            path.display()
        )));
    }
    let supersedes_raw = field(&pairs, "supersedes")?;
    let supersedes = if supersedes_raw == "none" {
        None
    } else {
        Some(
            supersedes_raw
                .parse::<u32>()
                .map_err(|_| corrupt("frontmatter 'supersedes' is not a u32 or 'none'"))?,
        )
    };
    let label_raw = field(&pairs, "content_label")?;
    let content_label = ContentLabel::parse(label_raw)
        .ok_or_else(|| corrupt(&format!("unknown content_label '{label_raw}'")))?;
    Ok(Entry {
        head: EntryHead {
            id: field(&pairs, "id")?.to_string(),
            version: parse_u32(&pairs, "version")?,
            supersedes,
            author: field(&pairs, "author")?.to_string(),
            content_label,
            created_unix: parse_i64(&pairs, "created_unix")?,
            content_sha256: sha,
        },
        body: body.to_string(),
    })
}

/// Parse and hash-verify one mailbox item file.
fn parse_mail(text: &str, path: &Path) -> Result<MailItem, String> {
    let (pairs, body) = split_frontmatter(text)?;
    if field(&pairs, "bloch_truth_mail")? != TRUTH_FORMAT_VERSION.to_string() {
        return Err(corrupt(&format!(
            "{}: unsupported bloch_truth_mail format",
            path.display()
        )));
    }
    let sha = field(&pairs, "content_sha256")?.to_string();
    if content_sha256(body.as_bytes()) != sha {
        return Err(corrupt(&format!(
            "{}: body hash does not match its frontmatter",
            path.display()
        )));
    }
    let claimed_by = field_opt(&pairs, "claimed_by").map(str::to_string);
    let claimed_unix = match field_opt(&pairs, "claimed_unix") {
        Some(raw) => Some(
            raw.parse::<i64>()
                .map_err(|_| corrupt("frontmatter 'claimed_unix' is not an i64"))?,
        ),
        None => None,
    };
    if claimed_by.is_some() != claimed_unix.is_some() {
        return Err(corrupt(&format!(
            "{}: claimed_by and claimed_unix must appear together",
            path.display()
        )));
    }
    Ok(MailItem {
        id: field(&pairs, "id")?.to_string(),
        from: field(&pairs, "from")?.to_string(),
        to: field(&pairs, "to")?.to_string(),
        created_unix: parse_i64(&pairs, "created_unix")?,
        content_sha256: sha,
        body: body.to_string(),
        claimed_by,
        claimed_unix,
    })
}

/// Write `content` to `path` atomically (temp file + rename). Used
/// where overwriting is the contract (manifest, claim stamp).
fn atomic_write(path: &Path, content: &str) -> Result<(), String> {
    let tmp = path.with_extension("tmp");
    fs::write(&tmp, content).map_err(|e| io_err(&format!("write {}", tmp.display()), &e))?;
    fs::rename(&tmp, path).map_err(|e| io_err(&format!("rename to {}", path.display()), &e))
}

/// Publish `content` at `path`, failing with a conflict error when
/// the name is already taken: the content is staged to a per-writer
/// temp file and hard-linked onto the target, which is atomic and
/// refuses to overwrite. This is what makes a racing write an
/// explicit conflict instead of a silent loss.
fn publish_new(path: &Path, content: &str) -> Result<(), String> {
    use std::sync::atomic::{AtomicU64, Ordering};
    static STAGE_SEQ: AtomicU64 = AtomicU64::new(0);
    let seq = STAGE_SEQ.fetch_add(1, Ordering::Relaxed);
    let tmp = path.with_extension(format!("tmp-{}-{seq}", std::process::id()));
    fs::write(&tmp, content).map_err(|e| io_err(&format!("write {}", tmp.display()), &e))?;
    let linked = fs::hard_link(&tmp, path);
    let removed = fs::remove_file(&tmp);
    match (linked, removed) {
        (Ok(()), Ok(())) => Ok(()),
        (Ok(()), Err(e)) => Err(io_err(
            &format!(
                "published {} but could not remove its staging file",
                path.display()
            ),
            &e,
        )),
        (Err(e), _) if e.kind() == std::io::ErrorKind::AlreadyExists => Err(format!(
            "truth_conflict: {} already exists; the write was refused, not merged",
            path.display()
        )),
        (Err(e), _) => Err(io_err(&format!("publish {}", path.display()), &e)),
    }
}

fn version_file_name(version: u32) -> String {
    format!("v{version:04}.md")
}

fn parse_version_file_name(name: &str) -> Option<u32> {
    name.strip_prefix('v')?
        .strip_suffix(".md")?
        .parse::<u32>()
        .ok()
}

/// Sorted entry ids present in a truth home (directory names only).
fn entry_ids(home: &Path) -> Result<Vec<String>, String> {
    let dir = home.join("entries");
    let mut ids: Vec<String> = Vec::new();
    let read = match fs::read_dir(&dir) {
        Ok(r) => r,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(ids),
        Err(e) => return Err(io_err(&format!("read {}", dir.display()), &e)),
    };
    for item in read {
        let item = item.map_err(|e| io_err("read entries dir", &e))?;
        if item
            .file_type()
            .map_err(|e| io_err("stat entry", &e))?
            .is_dir()
        {
            ids.push(item.file_name().to_string_lossy().into_owned());
        }
        if ids.len() > ENTRIES_MAX {
            return Err(corrupt(&format!(
                "store holds more than {ENTRIES_MAX} entries"
            )));
        }
    }
    ids.sort();
    Ok(ids)
}

/// All versions of one entry, parsed and hash-verified, ascending.
/// The directory name, the file names, and the frontmatter must
/// agree; any disagreement is corruption, not a guess.
fn load_entry_versions(home: &Path, id: &str) -> Result<Vec<Entry>, String> {
    let dir = home.join("entries").join(id);
    if !dir.is_dir() {
        return Err(not_found(&format!("entry '{id}' does not exist")));
    }
    let mut versions: Vec<Entry> = Vec::new();
    let read = fs::read_dir(&dir).map_err(|e| io_err(&format!("read {}", dir.display()), &e))?;
    for item in read {
        let item = item.map_err(|e| io_err("read entry dir", &e))?;
        let name = item.file_name().to_string_lossy().into_owned();
        let Some(file_version) = parse_version_file_name(&name) else {
            continue;
        };
        let text = read_file_bounded(&item.path())?;
        let entry = parse_entry(&text, &item.path())?;
        if entry.head.id != id || entry.head.version != file_version {
            return Err(corrupt(&format!(
                "{}: frontmatter (id {}, version {}) disagrees with its path",
                item.path().display(),
                entry.head.id,
                entry.head.version
            )));
        }
        versions.push(entry);
        if versions.len() > VERSIONS_PER_ENTRY_MAX as usize {
            return Err(corrupt(&format!(
                "entry '{id}' holds more than {VERSIONS_PER_ENTRY_MAX} versions"
            )));
        }
    }
    if versions.is_empty() {
        return Err(corrupt(&format!("entry '{id}' holds no version files")));
    }
    versions.sort_by_key(|e| e.head.version);
    for (i, entry) in versions.iter().enumerate() {
        let expected = (i + 1) as u32;
        if entry.head.version != expected {
            return Err(corrupt(&format!(
                "entry '{id}' version chain has a gap at version {expected}"
            )));
        }
        let expected_supersedes = if expected == 1 {
            None
        } else {
            Some(expected - 1)
        };
        if entry.head.supersedes != expected_supersedes {
            return Err(corrupt(&format!(
                "entry '{id}' version {expected} supersedes {:?}, expected {expected_supersedes:?}",
                entry.head.supersedes
            )));
        }
    }
    Ok(versions)
}

/// Every entry version in the home, parsed and verified.
fn scan_entries(home: &Path) -> Result<Vec<Entry>, String> {
    let mut all: Vec<Entry> = Vec::new();
    for id in entry_ids(home)? {
        all.extend(load_entry_versions(home, &id)?);
    }
    Ok(all)
}

const INDEX_SCHEMA: &str = "\
CREATE TABLE IF NOT EXISTS meta (key TEXT PRIMARY KEY, value TEXT NOT NULL);
CREATE TABLE IF NOT EXISTS entries (
    id TEXT NOT NULL,
    version INTEGER NOT NULL,
    supersedes INTEGER,
    author TEXT NOT NULL,
    content_label TEXT NOT NULL,
    created_unix INTEGER NOT NULL,
    content_sha256 TEXT NOT NULL,
    path TEXT NOT NULL,
    PRIMARY KEY (id, version)
);";

fn index_path(home: &Path) -> PathBuf {
    home.join(INDEX_FILE)
}

/// Open the index, creating it and its schema when absent.
fn index_open(home: &Path) -> Result<Connection, String> {
    let conn =
        Connection::open(index_path(home)).map_err(|e| corrupt(&format!("open index: {e}")))?;
    conn.execute_batch(INDEX_SCHEMA)
        .map_err(|e| corrupt(&format!("index schema: {e}")))?;
    conn.execute(
        "INSERT OR IGNORE INTO meta (key, value) VALUES ('format', ?1)",
        rusqlite::params![TRUTH_FORMAT_VERSION.to_string()],
    )
    .map_err(|e| corrupt(&format!("index meta: {e}")))?;
    Ok(conn)
}

fn index_insert(conn: &Connection, head: &EntryHead) -> Result<(), String> {
    conn.execute(
        "INSERT INTO entries (id, version, supersedes, author, content_label, created_unix, content_sha256, path)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        rusqlite::params![
            head.id,
            head.version,
            head.supersedes,
            head.author,
            head.content_label.as_str(),
            head.created_unix,
            head.content_sha256,
            format!("entries/{}/{}", head.id, version_file_name(head.version)),
        ],
    )
    .map_err(|e| corrupt(&format!("index insert {} v{}: {e}", head.id, head.version)))?;
    Ok(())
}

/// Rebuild the index of the home at `home` from its files alone.
/// Returns the number of indexed versions.
fn reindex_home(home: &Path) -> Result<usize, String> {
    let entries = scan_entries(home)?;
    let path = index_path(home);
    for suffix in ["", "-journal", "-wal", "-shm"] {
        let p = PathBuf::from(format!("{}{suffix}", path.display()));
        if p.exists() {
            fs::remove_file(&p).map_err(|e| io_err(&format!("remove {}", p.display()), &e))?;
        }
    }
    let mut conn = index_open(home)?;
    let tx = conn
        .transaction()
        .map_err(|e| corrupt(&format!("index transaction: {e}")))?;
    for entry in &entries {
        index_insert(&tx, &entry.head)?;
    }
    tx.commit()
        .map_err(|e| corrupt(&format!("index commit: {e}")))?;
    Ok(entries.len())
}

/// The canonical content manifest of the index at `home`: one line
/// per row, sorted by (id, version), hashed with SHA-256.
fn index_manifest_home(home: &Path) -> Result<String, String> {
    let path = index_path(home);
    if !path.exists() {
        return Err(not_found(
            "index does not exist; run reindex to build it from the files",
        ));
    }
    let conn = Connection::open(&path).map_err(|e| corrupt(&format!("open index: {e}")))?;
    let mut stmt = conn
        .prepare(
            "SELECT id, version, supersedes, author, content_label, created_unix, content_sha256, path
             FROM entries ORDER BY id, version",
        )
        .map_err(|e| corrupt(&format!("index query: {e}")))?;
    let rows = stmt
        .query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, u32>(1)?,
                row.get::<_, Option<u32>>(2)?,
                row.get::<_, String>(3)?,
                row.get::<_, String>(4)?,
                row.get::<_, i64>(5)?,
                row.get::<_, String>(6)?,
                row.get::<_, String>(7)?,
            ))
        })
        .map_err(|e| corrupt(&format!("index query: {e}")))?;
    let mut dump = String::new();
    for row in rows {
        let (id, version, supersedes, author, label, created, sha, rel) =
            row.map_err(|e| corrupt(&format!("index row: {e}")))?;
        let supersedes = match supersedes {
            Some(n) => n.to_string(),
            None => String::from("-"),
        };
        dump.push_str(&format!(
            "{id}|{version}|{supersedes}|{author}|{label}|{created}|{sha}|{rel}\n"
        ));
    }
    Ok(content_sha256(dump.as_bytes()))
}

/// The manifest text covering a home's truth files (entries and
/// mailbox): `<sha256>  <relative path>` lines sorted by path.
fn build_manifest(home: &Path) -> Result<String, String> {
    let mut files: Vec<PathBuf> = Vec::new();
    for sub in ["entries", "mailbox"] {
        collect_files(&home.join(sub), &mut files)?;
    }
    files.sort();
    let mut out = String::new();
    for file in &files {
        let bytes = fs::read(file).map_err(|e| io_err(&format!("read {}", file.display()), &e))?;
        let rel = file
            .strip_prefix(home)
            .map_err(|_| corrupt("manifest file escapes the truth home"))?;
        out.push_str(&format!("{}  {}\n", content_sha256(&bytes), rel.display()));
    }
    Ok(out)
}

fn collect_files(dir: &Path, out: &mut Vec<PathBuf>) -> Result<(), String> {
    let read = match fs::read_dir(dir) {
        Ok(r) => r,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(io_err(&format!("read {}", dir.display()), &e)),
    };
    for item in read {
        let item = item.map_err(|e| io_err("read dir", &e))?;
        let ty = item.file_type().map_err(|e| io_err("stat entry", &e))?;
        if ty.is_dir() {
            collect_files(&item.path(), out)?;
        } else if ty.is_file() {
            out.push(item.path());
        }
        if out.len() > EXPORT_FILES_MAX {
            return Err(corrupt(&format!(
                "tree holds more than {EXPORT_FILES_MAX} files"
            )));
        }
    }
    Ok(())
}

fn copy_tree(src: &Path, dst: &Path, count: &mut usize) -> Result<(), String> {
    let read = match fs::read_dir(src) {
        Ok(r) => r,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(io_err(&format!("read {}", src.display()), &e)),
    };
    fs::create_dir_all(dst).map_err(|e| io_err(&format!("create {}", dst.display()), &e))?;
    for item in read {
        let item = item.map_err(|e| io_err("read dir", &e))?;
        let ty = item.file_type().map_err(|e| io_err("stat entry", &e))?;
        let target = dst.join(item.file_name());
        if ty.is_dir() {
            copy_tree(&item.path(), &target, count)?;
        } else if ty.is_file() {
            fs::copy(item.path(), &target)
                .map_err(|e| io_err(&format!("copy {}", item.path().display()), &e))?;
            *count += 1;
            if *count > EXPORT_FILES_MAX {
                return Err(corrupt(&format!("export exceeds {EXPORT_FILES_MAX} files")));
            }
        }
    }
    Ok(())
}

/// Run git in `home` with the crate's hardening overrides plus a
/// fixed commit identity (checkpoints must not depend on the host's
/// git config). Output is drained; failure names the command and
/// git's stderr tail.
fn run_git_truth(home: &Path, args: &[&str]) -> Result<String, String> {
    let output = Command::new("git")
        .arg("--no-pager")
        .args([
            "-c",
            "core.fsmonitor=false",
            "-c",
            "core.pager=cat",
            "-c",
            "core.hooksPath=/dev/null",
            "-c",
            "user.name=bloch",
            "-c",
            "user.email=bloch@localhost",
        ])
        .arg("-C")
        .arg(home)
        .args(args)
        .output()
        .map_err(|e| io_err(&format!("spawn git {}", args.join(" ")), &e))?;
    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).into_owned())
    } else {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let tail: String = stderr
            .chars()
            .rev()
            .take(400)
            .collect::<String>()
            .chars()
            .rev()
            .collect();
        Err(format!(
            "truth_git: git {} failed: {}",
            args.join(" "),
            tail.trim()
        ))
    }
}

const EXPORT_README: &str = "\
# bloch truth export

This directory is a self-contained export of a bloch truth store
(agent-memory harvest, step 2, format 1). It needs no bloch binary.

- `entries/<id>/vNNNN.md` — one Markdown file per entry version.
  The frontmatter block between the `---` fences carries `id`,
  `version`, `supersedes`, `author`, `content_label`, `created_unix`
  and `content_sha256` (SHA-256 of the body bytes after the closing
  fence). Version files are immutable; a correction is a new
  version. The current version is the highest; follow `supersedes`
  links for the chain.
- `mailbox/pending/` and `mailbox/claimed/` — claim-once mailbox
  items, same frontmatter shape (`from`, `to`, plus `claimed_by` /
  `claimed_unix` once claimed).
- `index.sqlite` — a derived index over the entry files, rebuilt
  from them at export time. Read it with stock `sqlite3` (table
  `entries`). It is never the sole holder of anything.
- `MANIFEST.sha256` — SHA-256 of every truth file under `entries/`
  and `mailbox/`, one `<hash>  <path>` line per file, sorted.
  Verify with `sha256sum -c MANIFEST.sha256`.
- `.git/` — the checkpoint history, when the source store had one.
  Read it with stock `git log` / `git show`.
";

/// A handle on one truth store home. All state lives in the home's
/// files; the handle is a path and nothing more, so any number of
/// handles (or processes) may address the same store.
#[derive(Debug, Clone)]
pub struct TruthStore {
    home: PathBuf,
    git_init_error: Option<String>,
}

impl TruthStore {
    /// Bloch's XDG data home for the truth layer:
    /// `$XDG_DATA_HOME/bloch/truth`, else `~/.local/share/bloch/truth`.
    /// None when no home is resolvable.
    pub fn default_home() -> Option<PathBuf> {
        if let Some(x) = std::env::var_os("XDG_DATA_HOME") {
            if !x.is_empty() {
                return Some(PathBuf::from(x).join("bloch").join("truth"));
            }
        }
        std::env::var_os("HOME").map(|h| {
            PathBuf::from(h)
                .join(".local")
                .join("share")
                .join("bloch")
                .join("truth")
        })
    }

    /// Open the store at `home`, creating the layout when absent and
    /// initialising the git checkpoint repo when missing. A git
    /// failure at open is remembered and reported by
    /// [`TruthStore::checkpoint`]; the file truth works regardless —
    /// git is the checkpoint layer, never the truth.
    pub fn open(home: &Path) -> Result<TruthStore, String> {
        for sub in ["entries", "mailbox/pending", "mailbox/claimed"] {
            let dir = home.join(sub);
            fs::create_dir_all(&dir)
                .map_err(|e| io_err(&format!("create {}", dir.display()), &e))?;
        }
        let gitignore = home.join(".gitignore");
        if !gitignore.exists() {
            fs::write(&gitignore, GITIGNORE_TEXT)
                .map_err(|e| io_err(&format!("write {}", gitignore.display()), &e))?;
        }
        let mut git_init_error = None;
        if !home.join(".git").exists() {
            if let Err(e) = run_git_truth(home, &["init", "-q"]) {
                git_init_error = Some(e);
            }
        }
        Ok(TruthStore {
            home: home.to_path_buf(),
            git_init_error,
        })
    }

    /// The store's home directory.
    pub fn home(&self) -> &Path {
        &self.home
    }

    /// Create an entry's first version. Refuses when the id is taken
    /// (use [`TruthStore::supersede`]) or when a racing writer took
    /// the version name first (an explicit conflict, never a silent
    /// overwrite). The file lands before the index row; an index
    /// failure is reported and cured by [`TruthStore::reindex`].
    pub fn put(&self, input: &EntryInput) -> Result<EntryHead, String> {
        validate_id(&input.id)?;
        validate_field("author", &input.author)?;
        validate_body(&input.body)?;
        validate_created(input.created_unix)?;
        let dir = self.home.join("entries").join(&input.id);
        if dir.exists() {
            return Err(format!(
                "truth_conflict: entry '{}' already exists; use supersede",
                input.id
            ));
        }
        if entry_ids(&self.home)?.len() >= ENTRIES_MAX {
            return Err(invalid(&format!(
                "store already holds {ENTRIES_MAX} entries"
            )));
        }
        fs::create_dir_all(&dir).map_err(|e| io_err(&format!("create {}", dir.display()), &e))?;
        let head = EntryHead {
            id: input.id.clone(),
            version: 1,
            supersedes: None,
            author: input.author.clone(),
            content_label: input.content_label,
            created_unix: input.created_unix,
            content_sha256: content_sha256(input.body.as_bytes()),
        };
        publish_new(
            &dir.join(version_file_name(1)),
            &render_entry(&head, &input.body),
        )?;
        let conn = index_open(&self.home)?;
        index_insert(&conn, &head)?;
        Ok(head)
    }

    /// Append a new version to an existing entry. The content label
    /// is carried forward from the current version (a supersession
    /// corrects content, not governance). Racing supersessions of the
    /// same version number produce one success and one explicit
    /// conflict — never a silent loss.
    pub fn supersede(
        &self,
        id: &str,
        author: &str,
        body: &str,
        created_unix: i64,
    ) -> Result<EntryHead, String> {
        validate_id(id)?;
        validate_field("author", author)?;
        validate_body(body)?;
        validate_created(created_unix)?;
        let versions = load_entry_versions(&self.home, id)?;
        let current = versions
            .last()
            .ok_or_else(|| corrupt(&format!("entry '{id}' holds no versions")))?;
        let next = current.head.version + 1;
        if next > VERSIONS_PER_ENTRY_MAX {
            return Err(invalid(&format!(
                "entry '{id}' already holds {VERSIONS_PER_ENTRY_MAX} versions"
            )));
        }
        let head = EntryHead {
            id: id.to_string(),
            version: next,
            supersedes: Some(current.head.version),
            author: author.to_string(),
            content_label: current.head.content_label,
            created_unix,
            content_sha256: content_sha256(body.as_bytes()),
        };
        publish_new(
            &self
                .home
                .join("entries")
                .join(id)
                .join(version_file_name(next)),
            &render_entry(&head, body),
        )?;
        let conn = index_open(&self.home)?;
        index_insert(&conn, &head)?;
        Ok(head)
    }

    /// The current version of an entry, read from the files.
    pub fn get(&self, id: &str) -> Result<Entry, String> {
        validate_id(id)?;
        let versions = load_entry_versions(&self.home, id)?;
        versions
            .into_iter()
            .next_back()
            .ok_or_else(|| corrupt(&format!("entry '{id}' holds no versions")))
    }

    /// One specific version of an entry, read from the files.
    pub fn get_version(&self, id: &str, version: u32) -> Result<Entry, String> {
        validate_id(id)?;
        let versions = load_entry_versions(&self.home, id)?;
        versions
            .into_iter()
            .find(|e| e.head.version == version)
            .ok_or_else(|| not_found(&format!("entry '{id}' has no version {version}")))
    }

    /// The full version chain of an entry, ascending, every version
    /// hash-verified and every link checked.
    pub fn chain(&self, id: &str) -> Result<Vec<Entry>, String> {
        validate_id(id)?;
        load_entry_versions(&self.home, id)
    }

    /// Current heads of every entry, sorted by id, read from the files.
    pub fn list_entries(&self) -> Result<Vec<EntryHead>, String> {
        let mut heads: Vec<EntryHead> = Vec::new();
        for entry in scan_entries(&self.home)? {
            match heads.last_mut() {
                Some(last) if last.id == entry.head.id => *last = entry.head,
                _ => heads.push(entry.head),
            }
        }
        Ok(heads)
    }

    /// Delete the index and rebuild it from the files alone.
    /// Returns the number of indexed versions.
    pub fn reindex(&self) -> Result<usize, String> {
        reindex_home(&self.home)
    }

    /// SHA-256 of the index's canonical content manifest.
    pub fn index_manifest(&self) -> Result<String, String> {
        index_manifest_home(&self.home)
    }

    /// Post a mailbox item. Refuses when the id is already pending or
    /// claimed.
    pub fn mail_post(&self, input: &MailItemInput) -> Result<(), String> {
        validate_id(&input.id)?;
        validate_field("from", &input.from)?;
        validate_field("to", &input.to)?;
        validate_body(&input.body)?;
        validate_created(input.created_unix)?;
        let pending = self
            .home
            .join("mailbox/pending")
            .join(format!("{}.md", input.id));
        let claimed = self
            .home
            .join("mailbox/claimed")
            .join(format!("{}.md", input.id));
        if pending.exists() || claimed.exists() {
            return Err(format!(
                "truth_conflict: mailbox item '{}' already exists",
                input.id
            ));
        }
        if self.mail_count()? >= MAILBOX_ITEMS_MAX {
            return Err(invalid(&format!(
                "mailbox already holds {MAILBOX_ITEMS_MAX} items"
            )));
        }
        let item = MailItem {
            id: input.id.clone(),
            from: input.from.clone(),
            to: input.to.clone(),
            created_unix: input.created_unix,
            content_sha256: content_sha256(input.body.as_bytes()),
            body: input.body.clone(),
            claimed_by: None,
            claimed_unix: None,
        };
        publish_new(&pending, &render_mail(&item))
    }

    fn mail_count(&self) -> Result<usize, String> {
        let mut count = 0usize;
        for sub in ["pending", "claimed"] {
            let dir = self.home.join("mailbox").join(sub);
            let read = match fs::read_dir(&dir) {
                Ok(r) => r,
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
                Err(e) => return Err(io_err(&format!("read {}", dir.display()), &e)),
            };
            for item in read {
                let item = item.map_err(|e| io_err("read mailbox dir", &e))?;
                if item
                    .file_type()
                    .map_err(|e| io_err("stat mailbox item", &e))?
                    .is_file()
                {
                    count += 1;
                }
            }
        }
        Ok(count)
    }

    /// Claim one pending mailbox item: a single atomic rename, so
    /// exactly one claimant wins. The winner's stamp is written into
    /// the claimed file after the rename (the rename is the gate; the
    /// stamp is bookkeeping). Returns the item with its body.
    pub fn mail_claim(
        &self,
        id: &str,
        claimant: &str,
        claimed_unix: i64,
    ) -> Result<MailItem, String> {
        validate_id(id)?;
        validate_field("claimant", claimant)?;
        validate_created(claimed_unix)?;
        let pending = self.home.join("mailbox/pending").join(format!("{id}.md"));
        let claimed = self.home.join("mailbox/claimed").join(format!("{id}.md"));
        fs::rename(&pending, &claimed).map_err(|e| match e.kind() {
            std::io::ErrorKind::NotFound => not_found(&format!(
                "mailbox item '{id}' is not pending (already claimed or never posted)"
            )),
            _ => io_err(&format!("claim rename {}", pending.display()), &e),
        })?;
        let text = read_file_bounded(&claimed)?;
        let mut item = parse_mail(&text, &claimed)?;
        item.claimed_by = Some(claimant.to_string());
        item.claimed_unix = Some(claimed_unix);
        atomic_write(&claimed, &render_mail(&item))?;
        Ok(item)
    }

    /// List mailbox items from one side (`claimed` selects the
    /// claimed side), sorted by id, parsed and hash-verified.
    pub fn mail_list(&self, claimed_side: bool) -> Result<Vec<MailItem>, String> {
        let dir = self
            .home
            .join("mailbox")
            .join(if claimed_side { "claimed" } else { "pending" });
        let mut items: Vec<MailItem> = Vec::new();
        let read = match fs::read_dir(&dir) {
            Ok(r) => r,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(items),
            Err(e) => return Err(io_err(&format!("read {}", dir.display()), &e)),
        };
        for file in read {
            let file = file.map_err(|e| io_err("read mailbox dir", &e))?;
            if !file
                .file_type()
                .map_err(|e| io_err("stat mailbox item", &e))?
                .is_file()
            {
                continue;
            }
            let text = read_file_bounded(&file.path())?;
            items.push(parse_mail(&text, &file.path())?);
            if items.len() > MAILBOX_ITEMS_MAX {
                return Err(corrupt(&format!(
                    "mailbox holds more than {MAILBOX_ITEMS_MAX} items"
                )));
            }
        }
        items.sort_by(|a, b| a.id.cmp(&b.id));
        Ok(items)
    }

    /// Refresh `MANIFEST.sha256` and commit the truth files to the
    /// git checkpoint repo. A no-change checkpoint is success.
    pub fn checkpoint(&self, message: &str) -> Result<(), String> {
        validate_field("checkpoint message", message)?;
        if !self.home.join(".git").exists() {
            if let Some(e) = &self.git_init_error {
                return Err(e.clone());
            }
            run_git_truth(&self.home, &["init", "-q"])?;
        }
        let manifest = build_manifest(&self.home)?;
        atomic_write(&self.home.join(MANIFEST_FILE), &manifest)?;
        run_git_truth(
            &self.home,
            &[
                "add",
                "-A",
                "--",
                "entries",
                "mailbox",
                "MANIFEST.sha256",
                ".gitignore",
            ],
        )?;
        let status = run_git_truth(
            &self.home,
            &[
                "status",
                "--porcelain",
                "--",
                "entries",
                "mailbox",
                "MANIFEST.sha256",
                ".gitignore",
            ],
        )?;
        if status.trim().is_empty() {
            return Ok(());
        }
        run_git_truth(&self.home, &["commit", "-q", "-m", message])?;
        Ok(())
    }

    /// Write a self-contained export of the whole truth to `dest`
    /// (created when absent; must otherwise be an empty directory):
    /// the truth files, the checkpoint history when present, an index
    /// rebuilt from the exported files, a manifest, and a README in
    /// stock terms. Readable with a text editor, git, and sqlite3 —
    /// no bloch binary.
    pub fn export(&self, dest: &Path) -> Result<ExportReceipt, String> {
        if dest.exists() {
            let mut read =
                fs::read_dir(dest).map_err(|e| io_err(&format!("read {}", dest.display()), &e))?;
            if read.next().is_some() {
                return Err(invalid(&format!(
                    "export destination {} is not empty",
                    dest.display()
                )));
            }
        } else {
            fs::create_dir_all(dest)
                .map_err(|e| io_err(&format!("create {}", dest.display()), &e))?;
        }
        let mut files = 0usize;
        copy_tree(
            &self.home.join("entries"),
            &dest.join("entries"),
            &mut files,
        )?;
        copy_tree(
            &self.home.join("mailbox"),
            &dest.join("mailbox"),
            &mut files,
        )?;
        let git_src = self.home.join(".git");
        if git_src.is_dir() {
            copy_tree(&git_src, &dest.join(".git"), &mut files)?;
        }
        reindex_home(dest)?;
        let manifest = build_manifest(dest)?;
        atomic_write(&dest.join(MANIFEST_FILE), &manifest)?;
        atomic_write(&dest.join("EXPORT.md"), EXPORT_README)?;
        Ok(ExportReceipt {
            files,
            manifest_sha256: content_sha256(manifest.as_bytes()),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn head(version: u32, supersedes: Option<u32>, body: &str) -> EntryHead {
        EntryHead {
            id: "entry-one".to_string(),
            version,
            supersedes,
            author: "lane-test".to_string(),
            content_label: ContentLabel::Sfw,
            created_unix: 1_766_000_000,
            content_sha256: content_sha256(body.as_bytes()),
        }
    }

    #[test]
    fn entry_round_trip() {
        let body = "first line\nsecond line\n";
        let text = render_entry(&head(1, None, body), body);
        let parsed = parse_entry(&text, Path::new("v0001.md")).unwrap();
        assert_eq!(parsed.head, head(1, None, body));
        assert_eq!(parsed.body, body);
    }

    #[test]
    fn entry_parse_rejects_tampered_body() {
        let text = render_entry(&head(1, None, "original"), "original");
        let tampered = text.replace("original", "tampered");
        let err = parse_entry(&tampered, Path::new("v0001.md")).unwrap_err();
        assert!(err.contains("body hash"), "unexpected error: {err}");
    }

    #[test]
    fn mail_round_trip_with_claim_stamp() {
        let mut item = MailItem {
            id: "msg-1".to_string(),
            from: "lane-a".to_string(),
            to: "lane-b".to_string(),
            created_unix: 1_766_000_000,
            content_sha256: content_sha256(b"hello"),
            body: "hello".to_string(),
            claimed_by: None,
            claimed_unix: None,
        };
        let text = render_mail(&item);
        assert_eq!(parse_mail(&text, Path::new("msg-1.md")).unwrap(), item);
        item.claimed_by = Some("lane-b".to_string());
        item.claimed_unix = Some(1_766_000_100);
        let text = render_mail(&item);
        assert_eq!(parse_mail(&text, Path::new("msg-1.md")).unwrap(), item);
    }

    #[test]
    fn field_validation_rejects_newlines() {
        assert!(validate_field("author", "two\nlines").is_err());
        assert!(validate_field("author", "").is_err());
        assert!(validate_field("author", "fine").is_ok());
    }

    #[test]
    fn version_file_names_round_trip() {
        assert_eq!(version_file_name(1), "v0001.md");
        assert_eq!(version_file_name(1000), "v1000.md");
        assert_eq!(parse_version_file_name("v0042.md"), Some(42));
        assert_eq!(parse_version_file_name("notes.md"), None);
    }
}
