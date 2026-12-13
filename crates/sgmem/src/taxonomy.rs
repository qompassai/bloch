//! Closed taxonomies of record (DESIGN.md §3 and §4).
//!
//! Every state key the grouping core will ever emit comes from one of
//! these enums. Text that names a state outside the set is surfaced as
//! out-of-taxonomy by the deriver, never coerced into a member.

/// Outcome classes for a lane record (DESIGN.md §3.1, field #4).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum OutcomeClass {
    Landed,
    Complete,
    Pass,
    Fail,
    Blocked,
    Held,
    Partial,
    Stopped,
    NoResult,
}

impl OutcomeClass {
    /// All members, in taxonomy order.
    pub const ALL: [OutcomeClass; 9] = [
        OutcomeClass::Landed,
        OutcomeClass::Complete,
        OutcomeClass::Pass,
        OutcomeClass::Fail,
        OutcomeClass::Blocked,
        OutcomeClass::Held,
        OutcomeClass::Partial,
        OutcomeClass::Stopped,
        OutcomeClass::NoResult,
    ];

    /// The token as records write it.
    pub fn token(self) -> &'static str {
        match self {
            OutcomeClass::Landed => "LANDED",
            OutcomeClass::Complete => "COMPLETE",
            OutcomeClass::Pass => "PASS",
            OutcomeClass::Fail => "FAIL",
            OutcomeClass::Blocked => "BLOCKED",
            OutcomeClass::Held => "HELD",
            OutcomeClass::Partial => "PARTIAL",
            OutcomeClass::Stopped => "STOPPED",
            OutcomeClass::NoResult => "NO-RESULT",
        }
    }

    /// Parse a whole word as an outcome token; `None` if not a member.
    pub fn from_token(word: &str) -> Option<OutcomeClass> {
        OutcomeClass::ALL
            .iter()
            .copied()
            .find(|class| class.token() == word)
    }
}

/// Presentation states for retained items (DESIGN.md §4, A1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum PresentationState {
    DoneVerified,
    InFlight,
    BlockedHeld,
    Refused,
    NotStarted,
}

impl PresentationState {
    /// All members, in presentation (heading) order.
    pub const ALL: [PresentationState; 5] = [
        PresentationState::DoneVerified,
        PresentationState::InFlight,
        PresentationState::BlockedHeld,
        PresentationState::Refused,
        PresentationState::NotStarted,
    ];

    /// The heading text as the grouped serializer writes it.
    pub fn heading(self) -> &'static str {
        match self {
            PresentationState::DoneVerified => "done / verified",
            PresentationState::InFlight => "in-flight",
            PresentationState::BlockedHeld => "blocked / held",
            PresentationState::Refused => "refused",
            PresentationState::NotStarted => "not-started",
        }
    }
}

/// Task classes (DESIGN.md §3.1, field #1), plus the honest
/// `Unclassified` for records the deriver cannot place.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum TaskClass {
    LandingPush,
    ExtractionRe,
    BatteryTest,
    BuildImplementation,
    Design,
    Docs,
    ReviewAudit,
    Research,
    Unclassified,
}

impl TaskClass {
    /// The wire name used in group keys and JSON.
    pub fn name(self) -> &'static str {
        match self {
            TaskClass::LandingPush => "landing-push",
            TaskClass::ExtractionRe => "extraction-re",
            TaskClass::BatteryTest => "battery-test",
            TaskClass::BuildImplementation => "build-implementation",
            TaskClass::Design => "design",
            TaskClass::Docs => "docs",
            TaskClass::ReviewAudit => "review-audit",
            TaskClass::Research => "research",
            TaskClass::Unclassified => "unclassified",
        }
    }

    /// Parse a wire name back to a class; `None` if not a member.
    pub fn from_name(name: &str) -> Option<TaskClass> {
        [
            TaskClass::LandingPush,
            TaskClass::ExtractionRe,
            TaskClass::BatteryTest,
            TaskClass::BuildImplementation,
            TaskClass::Design,
            TaskClass::Docs,
            TaskClass::ReviewAudit,
            TaskClass::Research,
            TaskClass::Unclassified,
        ]
        .iter()
        .copied()
        .find(|class| class.name() == name)
    }
}

/// Where a signature field's value came from (DESIGN.md §5.1:
/// `field_provenance` is load-bearing — derived signal is never
/// presented as recorded fact, and absence is never a default).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Provenance {
    Recorded,
    Derived,
    Missing,
}

impl Provenance {
    /// The wire name used in JSON.
    pub fn name(self) -> &'static str {
        match self {
            Provenance::Recorded => "recorded",
            Provenance::Derived => "derived",
            Provenance::Missing => "missing",
        }
    }
}
