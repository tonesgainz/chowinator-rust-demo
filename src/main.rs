use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Finding {
    Supports,
    Contradicts,
    Mixed,
}

impl Finding {
    fn points(self) -> i32 {
        match self {
            Self::Supports => 1,
            Self::Contradicts => -1,
            Self::Mixed => 0,
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
enum Decision {
    Advance,
    Hold,
}

struct Assessment<'a> {
    sources: BTreeMap<&'a str, Finding>,
    score: i32,
    decision: Decision,
}

const THRESHOLD: i32 = 2;

fn assess<'a>(reports: &[(&'a str, Finding)]) -> Assessment<'a> {
    let mut sources = BTreeMap::new();
    for &(source, finding) in reports {
        sources
            .entry(source)
            .and_modify(|previous| {
                if *previous != finding {
                    *previous = Finding::Mixed;
                }
            })
            .or_insert(finding);
    }
    let score = sources.values().map(|finding| finding.points()).sum();
    let decision = if score >= THRESHOLD {
        Decision::Advance
    } else {
        Decision::Hold
    };
    Assessment {
        sources,
        score,
        decision,
    }
}

fn main() {
    use Finding::*;
    let reports = [
        ("Cedar Lab", Supports),
        ("Cedar Lab", Supports),
        ("Bay Lab", Contradicts),
        ("Aspen Lab", Supports),
    ];
    let result = assess(&reports);
    println!("Synthetic claim: Seed coating improves germination.");
    println!(
        "{} reports from {} labs",
        reports.len(),
        result.sources.len()
    );
    for (lab, finding) in result.sources {
        println!("{:+}  {lab} ({finding:?})", finding.points());
    }
    println!(
        "{:?} | score {} | advance to replication at {THRESHOLD} or above",
        result.decision, result.score
    );
}

#[cfg(test)]
mod tests {
    use super::{assess, Decision::*, Finding::*};

    #[test]
    fn repeated_report_cannot_trigger_replication() {
        assert_eq!(assess(&[("a", Supports); 3]).decision, Hold);
    }

    #[test]
    fn advances_at_threshold_unless_counterevidence_lowers_score() {
        let mut reports = vec![("a", Supports), ("b", Supports)];
        assert_eq!(assess(&reports).decision, Advance);
        reports.push(("c", Contradicts));
        assert_eq!(assess(&reports).decision, Hold);
    }

    #[test]
    fn conflicting_reports_stay_neutral_in_any_order() {
        for findings in [
            [Supports, Contradicts, Supports],
            [Contradicts, Supports, Supports],
            [Supports, Supports, Contradicts],
        ] {
            let result = assess(&findings.map(|f| ("a", f)));
            assert_eq!(result.sources["a"], Mixed);
            assert_eq!(result.score, 0);
        }
    }

    #[test]
    fn no_evidence_means_hold() {
        assert_eq!(assess(&[]).decision, Hold);
    }
}
