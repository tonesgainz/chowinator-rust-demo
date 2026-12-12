//! An auditable, deterministic decision policy for synthetic evidence.
#![forbid(unsafe_code)]

use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum Kind {
    DeskResearch,
    BuyerInterview,
    PaidCommitment,
    Simulation,
}

#[derive(Clone, Copy, Debug)]
pub struct Evidence<'a> {
    pub id: &'a str,
    pub kind: Kind,
    pub summary: &'a str,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Decision {
    Hold,
    Investigate,
    PilotCandidate,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum EvaluationError {
    EmptyField,
    DuplicateId(String),
}

impl std::fmt::Display for EvaluationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::EmptyField => f.write_str("evidence ID and summary must not be blank"),
            Self::DuplicateId(id) => write!(f, "duplicate evidence ID: {id}"),
        }
    }
}

impl std::error::Error for EvaluationError {}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Contribution {
    pub id: String,
    pub kind: Kind,
    pub points: u16,
    /// True when the item qualified but its category cap was already reached.
    pub capped: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Evaluation {
    pub score: u16,
    pub decision: Decision,
    pub reason: &'static str,
    pub contributions: Vec<Contribution>,
}

/// The score is a prioritization aid, not proof of actual demand.
/// Category caps prevent quantity from taking the place of better evidence.
pub fn evaluate(evidence: &[Evidence<'_>]) -> Result<Evaluation, EvaluationError> {
    let mut ids = BTreeSet::new();
    let mut ordered = evidence.to_vec();
    ordered.sort_unstable_by_key(|item| item.id.trim());

    let (mut research, mut interviews, mut payments) = (0, 0, 0);
    let mut contributions = Vec::with_capacity(evidence.len());
    for item in ordered {
        let id = item.id.trim();
        if id.is_empty() || item.summary.trim().is_empty() {
            return Err(EvaluationError::EmptyField);
        }
        if !ids.insert(id) {
            return Err(EvaluationError::DuplicateId(id.to_owned()));
        }
        let points = match item.kind {
            Kind::DeskResearch if research < 2 => {
                research += 1;
                10
            }
            Kind::BuyerInterview if interviews < 2 => {
                interviews += 1;
                20
            }
            Kind::PaidCommitment if payments == 0 => {
                payments += 1;
                40
            }
            _ => 0,
        };
        contributions.push(Contribution {
            id: id.to_owned(),
            kind: item.kind,
            points,
            capped: points == 0 && item.kind != Kind::Simulation,
        });
    }

    let score = contributions.iter().map(|item| item.points).sum();
    let (decision, reason) = if interviews > 0 && payments > 0 && score >= 70 {
        (
            Decision::PilotCandidate,
            "Buyer interview and paid commitment are present; review the pilot scope.",
        )
    } else if score > 0 {
        (
            Decision::Investigate,
            "Some evidence exists, but the pilot gate is not met.",
        )
    } else {
        (Decision::Hold, "No qualifying evidence of buyer demand.")
    };
    Ok(Evaluation {
        score,
        decision,
        reason,
        contributions,
    })
}

pub fn fixture(name: &str) -> Option<&'static [Evidence<'static>]> {
    const SIM: Evidence<'static> = Evidence {
        id: "sim-01",
        kind: Kind::Simulation,
        summary: "Fictional procurement committee simulation",
    };
    const DESK: Evidence<'static> = Evidence {
        id: "desk-01",
        kind: Kind::DeskResearch,
        summary: "Synthetic evidence of manual delivery reconciliation",
    };
    const BUYER: Evidence<'static> = Evidence {
        id: "buyer-01",
        kind: Kind::BuyerInterview,
        summary: "Fictional buyer describes a painful manual check",
    };
    const PAID: Evidence<'static> = Evidence {
        id: "paid-01",
        kind: Kind::PaidCommitment,
        summary: "Fictional receipt for a scoped pilot",
    };
    match name {
        "simulation-only" => Some(&[SIM]),
        "research-only" => Some(&[SIM, DESK]),
        "pilot-ready" => Some(&[SIM, DESK, BUYER, PAID]),
        _ => None,
    }
}
