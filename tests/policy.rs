use chowinator_rust_demo::{evaluate, fixture, Decision, EvaluationError, Evidence, Kind};

fn sample(id: &str, kind: Kind) -> Evidence<'_> {
    Evidence {
        id,
        kind,
        summary: "Synthetic evidence",
    }
}

#[test]
fn simulation_cannot_advance_a_pilot() {
    let result = evaluate(fixture("simulation-only").unwrap()).unwrap();
    assert_eq!((result.score, result.decision), (0, Decision::Hold));
}

#[test]
fn research_alone_is_not_validation() {
    let result = evaluate(fixture("research-only").unwrap()).unwrap();
    assert_eq!((result.score, result.decision), (10, Decision::Investigate));
}

#[test]
fn pilot_fixture_has_auditable_contributions() {
    let result = evaluate(fixture("pilot-ready").unwrap()).unwrap();
    assert_eq!(
        (result.score, result.decision),
        (70, Decision::PilotCandidate)
    );
    assert_eq!(
        result.contributions.iter().map(|c| c.points).sum::<u16>(),
        result.score
    );
}

#[test]
fn capped_evidence_without_a_paid_commitment_cannot_pass() {
    let items = [
        sample("a", Kind::BuyerInterview),
        sample("b", Kind::BuyerInterview),
        sample("c", Kind::DeskResearch),
        sample("d", Kind::DeskResearch),
        sample("e", Kind::DeskResearch),
    ];
    let result = evaluate(&items).unwrap();
    assert_eq!((result.score, result.decision), (60, Decision::Investigate));
    let capped: Vec<_> = result
        .contributions
        .iter()
        .filter(|c| c.capped)
        .map(|c| c.id.as_str())
        .collect();
    assert_eq!(capped, ["e"]);
    let mut reversed = items;
    reversed.reverse();
    assert_eq!(evaluate(&reversed).unwrap(), result);
}

#[test]
fn payment_without_a_buyer_interview_does_not_pass() {
    let result = evaluate(&[sample("a", Kind::PaidCommitment)]).unwrap();
    assert_eq!(result.decision, Decision::Investigate);
}

#[test]
fn malformed_evidence_fails_closed() {
    let items = [
        sample("a", Kind::DeskResearch),
        sample(" a ", Kind::PaidCommitment),
    ];
    assert_eq!(
        evaluate(&items),
        Err(EvaluationError::DuplicateId("a".to_owned()))
    );
    assert_eq!(
        evaluate(&[sample(" ", Kind::DeskResearch)]),
        Err(EvaluationError::EmptyField)
    );
}

#[test]
fn category_caps_and_total_are_bounded() {
    let items = [
        sample("a", Kind::DeskResearch),
        sample("b", Kind::DeskResearch),
        sample("c", Kind::BuyerInterview),
        sample("d", Kind::BuyerInterview),
        sample("e", Kind::PaidCommitment),
        sample("f", Kind::PaidCommitment),
    ];
    assert_eq!(evaluate(&items).unwrap().score, 100);
}

#[test]
fn simulations_are_not_reported_as_capped() {
    let result = evaluate(fixture("simulation-only").unwrap()).unwrap();
    assert!(result.contributions.iter().all(|c| !c.capped));
}
