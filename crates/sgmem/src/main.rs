//! sgmem CLI: derive / group / query / summaries.
//!
//! Exit codes: 0 success, 2 usage error, 3 input error (typed,
//! bounded messages; no panics on external data).

#![forbid(unsafe_code)]

use sgmem::established::established_set;
use sgmem::group::{derive_signature, group_signatures, query_group};
use sgmem::json::{established_json, grouping_json, signature_json};
use sgmem::present::{boundary_facts, serialize_flat, serialize_grouped};
use sgmem::record::{OutcomeParse, parse_record};
use sgmem::taxonomy::{OutcomeClass, TaskClass};
use sgmem::{CORPUS_RECORDS_MAX, RECORD_BYTES_MAX};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

fn read_record(path: &Path) -> Result<String, String> {
    let metadata =
        std::fs::metadata(path).map_err(|err| format!("stat {}: {err}", path.display()))?;
    if metadata.len() > RECORD_BYTES_MAX as u64 {
        return Err(format!(
            "{} exceeds the {RECORD_BYTES_MAX}-byte record cap",
            path.display()
        ));
    }
    std::fs::read_to_string(path).map_err(|err| format!("read {}: {err}", path.display()))
}

fn origin_lane_of(path: &Path) -> String {
    path.parent()
        .and_then(|parent| parent.file_name())
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default()
}

fn record_name_of(path: &Path) -> String {
    path.file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// Load a corpus directory: every `*.md` file at the top level and
/// one level down (`<lane>/RECORD.md`), in path order. Record names
/// are paths relative to the corpus root, so origin lanes survive.
fn load_corpus(
    dir: &Path,
) -> Result<Vec<(String, sgmem::record::RecordFacts, OutcomeParse)>, String> {
    let mut paths: Vec<PathBuf> = Vec::new();
    let entries =
        std::fs::read_dir(dir).map_err(|err| format!("read_dir {}: {err}", dir.display()))?;
    for entry in entries {
        let entry = entry.map_err(|err| format!("read_dir entry: {err}"))?;
        let path = entry.path();
        if path.extension().is_some_and(|ext| ext == "md") {
            paths.push(path);
        } else if path.is_dir() {
            let inner = std::fs::read_dir(&path)
                .map_err(|err| format!("read_dir {}: {err}", path.display()))?;
            for inner_entry in inner {
                let inner_entry = inner_entry.map_err(|err| format!("read_dir entry: {err}"))?;
                let inner_path = inner_entry.path();
                if inner_path.extension().is_some_and(|ext| ext == "md") {
                    paths.push(inner_path);
                }
            }
        }
    }
    paths.sort();
    if paths.len() > CORPUS_RECORDS_MAX {
        return Err(format!(
            "corpus holds {} records, over the {CORPUS_RECORDS_MAX} cap",
            paths.len()
        ));
    }
    let mut loaded = Vec::new();
    for path in &paths {
        let text = read_record(path)?;
        let facts = parse_record(&text, &origin_lane_of(path));
        let outcome = facts.outcome.clone();
        let name = path
            .strip_prefix(dir)
            .map(|rel| rel.to_string_lossy().into_owned())
            .unwrap_or_else(|_| record_name_of(path));
        loaded.push((name, facts, outcome));
    }
    Ok(loaded)
}

fn cmd_derive(path: &Path) -> Result<String, String> {
    let text = read_record(path)?;
    let facts = parse_record(&text, &origin_lane_of(path));
    let signature = derive_signature(&record_name_of(path), &facts);
    Ok(signature_json(&signature))
}

fn cmd_group(dir: &Path) -> Result<String, String> {
    let loaded = load_corpus(dir)?;
    let items: Vec<_> = loaded
        .iter()
        .map(|(name, facts, outcome)| (derive_signature(name, facts), outcome.clone()))
        .collect();
    Ok(grouping_json(&group_signatures(&items)))
}

fn cmd_query(dir: &Path, class_name: &str, outcome_token: &str) -> Result<String, String> {
    let class = TaskClass::from_name(class_name)
        .ok_or_else(|| format!("unknown task class: {class_name}"))?;
    let outcome = OutcomeClass::from_token(outcome_token)
        .ok_or_else(|| format!("unknown outcome token: {outcome_token}"))?;
    let loaded = load_corpus(dir)?;
    let items: Vec<_> = loaded
        .iter()
        .map(|(name, facts, outcome)| (derive_signature(name, facts), outcome.clone()))
        .collect();
    let grouping = group_signatures(&items);
    let members = query_group(&grouping, (class, outcome));
    Ok(members.join("\n"))
}

fn cmd_summaries(path: &Path, boundary_index: usize, out_dir: &Path) -> Result<String, String> {
    let text = read_record(path)?;
    let facts = parse_record(&text, &origin_lane_of(path));
    if boundary_index > facts.phases.len() {
        return Err(format!(
            "boundary {boundary_index} beyond {} phases",
            facts.phases.len()
        ));
    }
    let boundary = boundary_facts(&facts, boundary_index);
    std::fs::create_dir_all(out_dir)
        .map_err(|err| format!("mkdir {}: {err}", out_dir.display()))?;
    let flat = serialize_flat(&boundary);
    let grouped = serialize_grouped(&boundary);
    std::fs::write(out_dir.join("flat.md"), &flat).map_err(|err| format!("write flat: {err}"))?;
    std::fs::write(out_dir.join("grouped.md"), &grouped)
        .map_err(|err| format!("write grouped: {err}"))?;
    let record_path = path.to_string_lossy().into_owned();
    let established = established_set(&text, boundary_index, &record_path);
    std::fs::write(
        out_dir.join("established.json"),
        established_json(&established),
    )
    .map_err(|err| format!("write established: {err}"))?;
    Ok(format!(
        "flat {} bytes, grouped {} bytes, established {} paths / {} gates",
        flat.len(),
        grouped.len(),
        established.cited_paths.len(),
        established.gates.len()
    ))
}

fn run(args: &[String]) -> Result<String, String> {
    match args.first().map(String::as_str) {
        Some("derive") if args.len() == 2 => cmd_derive(Path::new(&args[1])),
        Some("group") if args.len() == 2 => cmd_group(Path::new(&args[1])),
        Some("query") if args.len() == 4 => cmd_query(Path::new(&args[1]), &args[2], &args[3]),
        Some("summaries") if args.len() == 4 => {
            let boundary: usize = args[2]
                .parse()
                .map_err(|_| format!("boundary not a number: {}", args[2]))?;
            cmd_summaries(Path::new(&args[1]), boundary, Path::new(&args[3]))
        }
        _ => Err("usage: sgmem derive <record.md> | group <corpus-dir> | \
             query <corpus-dir> <task-class> <OUTCOME> | \
             summaries <record.md> <boundary-index> <out-dir>"
            .to_string()),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(output) => {
            println!("{output}");
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("sgmem: {message}");
            ExitCode::from(3)
        }
    }
}
