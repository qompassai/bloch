//! sgmem — State-Grouped Task Memory, Phase 1 grouping core.
//!
//! Implements Part A of the estate design of record
//! (`state-grouped-memory-design-20261212/DESIGN.md`): state-grouped
//! presentation of retained task memory at context boundaries, over
//! the closed taxonomies of §3–§4, with the §5.1 signature shape
//! and its load-bearing `field_provenance`.
//!
//! Contracts held across the crate:
//! - Derivation is deterministic and stated in code; a field the
//!   deriver cannot place is `missing`, never a default.
//! - A state key outside the closed taxonomy quarantines the item;
//!   it is never silently grouped.
//! - Both serializers consume one parsed fact set, so the flat and
//!   grouped layouts carry identical facts (DESIGN.md §4).
//! - Grouping output is byte-deterministic for a fixed corpus.

#![forbid(unsafe_code)]

pub mod established;
pub mod group;
pub mod json;
pub mod present;
pub mod record;
pub mod taxonomy;

/// Maximum bytes of one record the CLI will read (records of record
/// are far smaller; the cap keeps derivation bounded).
pub const RECORD_BYTES_MAX: usize = 4 * 1024 * 1024;
/// Maximum records in one corpus the CLI will group.
pub const CORPUS_RECORDS_MAX: usize = 4096;
