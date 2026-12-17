//! Acceptance battery for the truth layer (agent-memory harvest,
//! step 2): the bar-5 / bar-7 re-run controls from the lane brief,
//! against fixture corpora only. (a) index deleted and corrupted in
//! turn — reindex from the files reproduces the index content
//! manifest byte-identically; (b) superseded versions retrievable
//! byte-identical, current view shows the successor, chain intact;
//! (c) claim race — exactly one successful claim per mailbox item,
//! counted mechanically; (d) standing export read with stock tools
//! (text files parsed here by an independent mini-parser, git and
//! rusqlite directly), no bloch logic — every fixture item
//! recoverable. Plus the bar-1 analogue for this layer: concurrent
//! supersessions never silently lose a write.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

use bloch::truth::{EntryInput, MailItemInput, TruthStore};
use bloch::ContentLabel;
use sha2::{Digest, Sha256};

static FIXTURE_SEQ: AtomicU64 = AtomicU64::new(0);

struct Fixture {
    home: PathBuf,
}

impl Fixture {
    fn new(tag: &str) -> (Fixture, TruthStore) {
        let seq = FIXTURE_SEQ.fetch_add(1, Ordering::Relaxed);
        let home = std::env::temp_dir().join(format!(
            "bloch-truth-test-{}-{tag}-{seq}",
            std::process::id()
        ));
        let store = TruthStore::open(&home).expect("open fixture store");
        (Fixture { home }, store)
    }

    fn export_dest(&self, tag: &str) -> PathBuf {
        self.home.parent().expect("fixture parent").join(format!(
            "{}-export-{tag}",
            self.home
                .file_name()
                .expect("fixture name")
                .to_string_lossy()
        ))
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        // Best-effort fixture cleanup; a leftover temp dir is noise,
        // not a test result.
        std::fs::remove_dir_all(&self.home).ok();
    }
}

fn entry_input(id: &str, body: &str, created_unix: i64) -> EntryInput {
    EntryInput {
        id: id.to_string(),
        author: "lane-test".to_string(),
        content_label: ContentLabel::Sfw,
        body: body.to_string(),
        created_unix,
    }
}

fn mail_input(id: &str, body: &str, created_unix: i64) -> MailItemInput {
    MailItemInput {
        id: id.to_string(),
        from: "lane-test".to_string(),
        to: "lane-peer".to_string(),
        body: body.to_string(),
        created_unix,
    }
}

fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    digest.iter().map(|b| format!("{b:02x}")).collect()
}

/// Build the shared corpus: alpha with 3 versions, beta with 1,
/// gamma with 2 (6 version files, 3 entries).
fn build_corpus(store: &TruthStore) {
    store
        .put(&entry_input("alpha", "alpha body one\n", 1_766_000_001))
        .expect("put alpha");
    store
        .supersede("alpha", "lane-test", "alpha body two\n", 1_766_000_002)
        .expect("supersede alpha to v2");
    store
        .supersede("alpha", "lane-test", "alpha body three\n", 1_766_000_003)
        .expect("supersede alpha to v3");
    store
        .put(&entry_input("beta", "beta body\n", 1_766_000_004))
        .expect("put beta");
    store
        .put(&entry_input("gamma", "gamma body one\n", 1_766_000_005))
        .expect("put gamma");
    store
        .supersede("gamma", "lane-test", "gamma body two\n", 1_766_000_006)
        .expect("supersede gamma to v2");
}

#[test]
fn control_a_reindex_reproduces_index_after_delete_and_corruption() {
    let (fixture, store) = Fixture::new("reindex");
    build_corpus(&store);
    let indexed = store.reindex().expect("initial reindex");
    assert_eq!(indexed, 6);
    let manifest_before = store.index_manifest().expect("manifest before");

    // Deletion: drop the index file entirely; rebuild from files.
    std::fs::remove_file(fixture.home.join("index.sqlite")).expect("delete index");
    assert_eq!(store.reindex().expect("reindex after delete"), 6);
    assert_eq!(
        store.index_manifest().expect("manifest after delete"),
        manifest_before,
        "index manifest changed after delete + reindex"
    );

    // Corruption by garbage bytes over the index file.
    std::fs::write(fixture.home.join("index.sqlite"), b"not a database at all")
        .expect("corrupt index bytes");
    assert_eq!(store.reindex().expect("reindex after garbage"), 6);
    assert_eq!(
        store.index_manifest().expect("manifest after garbage"),
        manifest_before,
        "index manifest changed after corruption + reindex"
    );

    // Corruption by a plausible-but-wrong row edit: detectable in
    // the manifest, cured by reindex.
    {
        let conn = rusqlite::Connection::open(fixture.home.join("index.sqlite"))
            .expect("open index for tampering");
        conn.execute(
            "UPDATE entries SET author = 'tampered' WHERE id = 'alpha' AND version = 1",
            [],
        )
        .expect("tamper one row");
    }
    assert_ne!(
        store.index_manifest().expect("manifest after tamper"),
        manifest_before,
        "a tampered row must change the content manifest"
    );
    assert_eq!(store.reindex().expect("reindex after tamper"), 6);
    assert_eq!(
        store.index_manifest().expect("manifest after cure"),
        manifest_before,
        "index manifest changed after tamper + reindex"
    );
}

#[test]
fn control_b_superseded_versions_stay_byte_identical() {
    let (fixture, store) = Fixture::new("supersede");
    let body1 = "original finding — café, naïve, ünïcode\nsecond line\n";
    let body2 = "corrected finding\n";
    let body3 = "final finding\n";
    store
        .put(&entry_input("finding", body1, 1_766_000_010))
        .expect("put finding");
    let v1_path = fixture.home.join("entries/finding/v0001.md");
    let v1_bytes_before = std::fs::read(&v1_path).expect("read v1 file");

    store
        .supersede("finding", "lane-test", body2, 1_766_000_011)
        .expect("supersede to v2");
    store
        .supersede("finding", "lane-test", body3, 1_766_000_012)
        .expect("supersede to v3");

    // The superseded file is untouched on disk, byte for byte.
    let v1_bytes_after = std::fs::read(&v1_path).expect("re-read v1 file");
    assert_eq!(v1_bytes_before, v1_bytes_after, "v1 file changed on disk");

    // Retrieval: old version byte-identical, current shows successor.
    assert_eq!(store.get_version("finding", 1).expect("get v1").body, body1);
    assert_eq!(store.get_version("finding", 2).expect("get v2").body, body2);
    let current = store.get("finding").expect("get current");
    assert_eq!(current.body, body3);
    assert_eq!(current.head.version, 3);

    // Chain: intact, ascending, links verified by the reader itself.
    let chain = store.chain("finding").expect("chain");
    assert_eq!(chain.len(), 3);
    assert_eq!(chain[0].head.supersedes, None);
    assert_eq!(chain[1].head.supersedes, Some(1));
    assert_eq!(chain[2].head.supersedes, Some(2));
    assert_eq!(chain[0].body, body1);
}

#[test]
fn control_c_claim_race_exactly_one_winner_per_item() {
    let (_fixture, store) = Fixture::new("claim-race");
    let items = 12usize;
    let racers = 8usize;
    for i in 0..items {
        store
            .mail_post(&mail_input(
                &format!("item-{i:02}"),
                &format!("payload {i}\n"),
                1_766_000_100 + i as i64,
            ))
            .expect("post item");
    }

    let mut total_successes = 0usize;
    for i in 0..items {
        let id = format!("item-{i:02}");
        let results: Vec<Result<String, String>> = std::thread::scope(|scope| {
            let handles: Vec<_> = (0..racers)
                .map(|r| {
                    let store_ref = &store;
                    let id_ref = &id;
                    scope.spawn(move || {
                        store_ref
                            .mail_claim(id_ref, &format!("claimer-{r}"), 1_766_000_500)
                            .map(|item| item.claimed_by.expect("winner is stamped"))
                    })
                })
                .collect();
            handles
                .into_iter()
                .map(|h| h.join().expect("racer thread panicked"))
                .collect()
        });
        let successes: Vec<&String> = results.iter().filter_map(|r| r.as_ref().ok()).collect();
        assert_eq!(
            successes.len(),
            1,
            "item {id}: expected exactly one successful claim, got {}",
            successes.len()
        );
        total_successes += successes.len();

        // The winner's claim carries the posted body, and the item
        // is claimed exactly once under the winner's name.
        let claimed = store.mail_list(true).expect("list claimed");
        let mine: Vec<_> = claimed.iter().filter(|item| item.id == id).collect();
        assert_eq!(mine.len(), 1, "item {id} claimed more than once");
        assert_eq!(mine[0].body, format!("payload {i}\n"));
        assert_eq!(mine[0].claimed_by.as_deref(), Some(successes[0].as_str()));

        // Even the winner cannot claim it twice.
        assert!(
            store.mail_claim(&id, successes[0], 1_766_000_600).is_err(),
            "item {id}: a second claim must fail"
        );
    }
    assert_eq!(total_successes, items);
    assert_eq!(store.mail_list(false).expect("list pending").len(), 0);
    assert_eq!(store.mail_list(true).expect("list claimed").len(), items);
}

#[test]
fn concurrent_supersede_never_silently_loses_a_write() {
    let (_fixture, store) = Fixture::new("supersede-race");
    store
        .put(&entry_input("raced", "base body\n", 1_766_000_200))
        .expect("put raced");
    let attempts = 20usize;
    let outcomes: Vec<(Vec<String>, usize, Vec<String>)> = std::thread::scope(|scope| {
        let handles: Vec<_> = (0..2)
            .map(|writer| {
                let store_ref = &store;
                scope.spawn(move || {
                    let mut landed: Vec<String> = Vec::new();
                    let mut conflicts = 0usize;
                    let mut other: Vec<String> = Vec::new();
                    for n in 0..attempts {
                        let body = format!("writer {writer} attempt {n}\n");
                        match store_ref.supersede(
                            "raced",
                            "lane-test",
                            &body,
                            1_766_000_300 + n as i64,
                        ) {
                            Ok(_) => landed.push(body),
                            Err(e) if e.contains("truth_conflict") => conflicts += 1,
                            Err(e) => other.push(e),
                        }
                    }
                    (landed, conflicts, other)
                })
            })
            .collect();
        handles
            .into_iter()
            .map(|h| h.join().expect("writer thread panicked"))
            .collect()
    });

    let mut landed_bodies: BTreeSet<String> = BTreeSet::new();
    let mut conflicts = 0usize;
    for (landed, writer_conflicts, other) in &outcomes {
        assert!(other.is_empty(), "unexpected supersede errors: {other:?}");
        conflicts += writer_conflicts;
        for body in landed {
            assert!(landed_bodies.insert(body.clone()), "body landed twice");
        }
    }
    assert_eq!(
        landed_bodies.len() + conflicts,
        2 * attempts,
        "every attempt must land or conflict explicitly"
    );
    let chain = store.chain("raced").expect("chain after race");
    assert_eq!(chain.len(), 1 + landed_bodies.len());
    let chain_bodies: BTreeSet<String> = chain.iter().skip(1).map(|e| e.body.clone()).collect();
    assert_eq!(
        chain_bodies, landed_bodies,
        "every landed body must be retrievable in the chain"
    );
}

/// An independent frontmatter reader for the export control: splits
/// the fences and `key: value` lines directly, sharing no code with
/// the implementation under test.
fn read_export_entry(path: &Path) -> (Vec<(String, String)>, String) {
    let text = std::fs::read_to_string(path).expect("read export entry");
    let rest = text.strip_prefix("---\n").expect("export entry fence");
    let close = rest.find("\n---\n").expect("export entry close fence");
    let mut pairs = Vec::new();
    for line in rest[..close].lines() {
        let (k, v) = line.split_once(": ").expect("export frontmatter line");
        pairs.push((k.to_string(), v.to_string()));
    }
    (pairs, rest[close + 5..].to_string())
}

#[test]
fn control_d_export_is_self_sufficient_with_stock_tools() {
    let (fixture, store) = Fixture::new("export");
    build_corpus(&store);
    store
        .mail_post(&mail_input(
            "note-pending",
            "still waiting\n",
            1_766_000_020,
        ))
        .expect("post pending");
    store
        .mail_post(&mail_input(
            "note-claimed",
            "already taken\n",
            1_766_000_021,
        ))
        .expect("post claimed");
    store
        .mail_claim("note-claimed", "lane-peer", 1_766_000_022)
        .expect("claim one");
    store.checkpoint("fixture corpus").expect("checkpoint");

    let dest = fixture.export_dest("d");
    let receipt = store.export(&dest).expect("export");
    assert!(receipt.files > 0);

    // Every entry version recoverable from the exported text files
    // alone, hashes verified with an independent SHA-256.
    let mut version_files = 0usize;
    for id in ["alpha", "beta", "gamma"] {
        let dir = dest.join("entries").join(id);
        let mut names: Vec<String> = std::fs::read_dir(&dir)
            .expect("read export entry dir")
            .map(|e| {
                e.expect("dir entry")
                    .file_name()
                    .to_string_lossy()
                    .into_owned()
            })
            .collect();
        names.sort();
        for name in names {
            let (pairs, body) = read_export_entry(&dir.join(&name));
            let recorded = pairs
                .iter()
                .find(|(k, _)| k == "content_sha256")
                .map(|(_, v)| v.clone())
                .expect("export frontmatter carries the hash");
            assert_eq!(recorded, sha256_hex(body.as_bytes()), "{id}/{name} hash");
            version_files += 1;
        }
    }
    assert_eq!(version_files, 6);

    // Mailbox items recoverable the same way.
    let (pairs, body) = read_export_entry(&dest.join("mailbox/claimed/note-claimed.md"));
    assert_eq!(body, "already taken\n");
    assert_eq!(
        pairs
            .iter()
            .find(|(k, _)| k == "claimed_by")
            .map(|(_, v)| v.as_str()),
        Some("lane-peer")
    );
    let (_, body) = read_export_entry(&dest.join("mailbox/pending/note-pending.md"));
    assert_eq!(body, "still waiting\n");

    // The exported index reads with stock rusqlite (the sqlite3
    // face) and agrees with the files.
    {
        let conn =
            rusqlite::Connection::open(dest.join("index.sqlite")).expect("open export index");
        let count: i64 = conn
            .query_row("SELECT count(*) FROM entries", [], |row| row.get(0))
            .expect("count export index rows");
        assert_eq!(count, 6);
        let sha: String = conn
            .query_row(
                "SELECT content_sha256 FROM entries WHERE id = 'alpha' AND version = 1",
                [],
                |row| row.get(0),
            )
            .expect("read one export index row");
        assert_eq!(sha, sha256_hex(b"alpha body one\n"));
    }

    // The manifest verifies line by line against the exported files.
    let manifest = std::fs::read_to_string(dest.join("MANIFEST.sha256")).expect("read manifest");
    let mut manifest_lines = 0usize;
    for line in manifest.lines() {
        let (hash, rel) = line.split_once("  ").expect("manifest line shape");
        let bytes = std::fs::read(dest.join(rel)).expect("manifest file present");
        assert_eq!(hash, sha256_hex(&bytes), "manifest hash for {rel}");
        manifest_lines += 1;
    }
    assert_eq!(manifest_lines, 8, "6 entry versions + 2 mailbox items");

    // The checkpoint history reads with stock git.
    let log = Command::new("git")
        .arg("-C")
        .arg(&dest)
        .args(["log", "--oneline"])
        .output()
        .expect("run git log on export");
    assert!(log.status.success(), "git log failed on the export");
    assert!(
        String::from_utf8_lossy(&log.stdout).contains("fixture corpus"),
        "export git history lacks the checkpoint commit"
    );

    // The README names the stock-tool reading routes.
    let readme = std::fs::read_to_string(dest.join("EXPORT.md")).expect("read EXPORT.md");
    assert!(readme.contains("sqlite3") && readme.contains("sha256sum -c"));

    // Cleanup the export dir (outside the fixture home).
    std::fs::remove_dir_all(&dest).ok();
}

#[test]
fn truth_store_refusals_are_explicit() {
    let (_fixture, store) = Fixture::new("refusals");
    store
        .put(&entry_input("solo", "one\n", 1_766_000_030))
        .expect("put solo");
    assert!(store
        .put(&entry_input("solo", "again\n", 1_766_000_031))
        .is_err());
    assert!(store
        .supersede("missing", "lane-test", "x\n", 1_766_000_032)
        .is_err());
    assert!(store.get_version("solo", 9).is_err());
    assert!(store
        .mail_claim("missing", "lane-peer", 1_766_000_033)
        .is_err());
    store
        .mail_post(&mail_input("once", "body\n", 1_766_000_034))
        .expect("post once");
    assert!(store
        .mail_post(&mail_input("once", "body\n", 1_766_000_035))
        .is_err());
}

#[test]
fn cli_truth_and_mailbox_smoke() {
    let (fixture, _store) = Fixture::new("cli");
    let bin = env!("CARGO_BIN_EXE_bloch");
    let home = fixture.home.to_string_lossy().into_owned();
    let run = |args: &[&str]| {
        Command::new(bin)
            .args(args)
            .output()
            .expect("run bloch binary")
    };

    let put = run(&[
        "truth",
        "--home",
        &home,
        "put",
        "--id",
        "cli-entry",
        "--author",
        "lane-cli",
        "--label",
        "sfw",
        "--body",
        "via the cli\n",
        "--created-unix",
        "1766000040",
    ]);
    assert!(
        put.status.success(),
        "cli put failed: {}",
        String::from_utf8_lossy(&put.stderr)
    );
    let get = run(&["truth", "--home", &home, "get", "--id", "cli-entry"]);
    assert!(get.status.success());
    assert!(String::from_utf8_lossy(&get.stdout).contains("via the cli"));

    let post = run(&[
        "mailbox",
        "--home",
        &home,
        "post",
        "--id",
        "cli-note",
        "--from",
        "lane-cli",
        "--to",
        "lane-peer",
        "--body",
        "claim me\n",
        "--created-unix",
        "1766000041",
    ]);
    assert!(post.status.success());
    let claim = run(&[
        "mailbox",
        "--home",
        &home,
        "claim",
        "--id",
        "cli-note",
        "--claimant",
        "lane-peer",
    ]);
    assert!(claim.status.success());
    let claim_again = run(&[
        "mailbox",
        "--home",
        &home,
        "claim",
        "--id",
        "cli-note",
        "--claimant",
        "lane-peer",
    ]);
    assert!(
        !claim_again.status.success(),
        "a second CLI claim must fail"
    );
}
