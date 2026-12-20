use launchy::domain::Severity;
use launchy::gamecheck::policy::{CheckAction, DecisionPolicy};

#[test]
fn minor_errors_continue() {
    let mut policy = DecisionPolicy::default();
    assert_eq!(policy.decide(Severity::Minor), CheckAction::Continue);
    assert_eq!(policy.minor_errors, 1);
}

#[test]
fn moderate_error_stops_gracefully() {
    let mut policy = DecisionPolicy::default();
    assert_eq!(
        policy.decide(Severity::Moderate),
        CheckAction::StopGracefully
    );
}

#[test]
fn critical_error_stops_immediately() {
    let mut policy = DecisionPolicy::default();
    assert_eq!(
        policy.decide(Severity::Critical),
        CheckAction::StopImmediately
    );
    assert_eq!(policy.critical_errors, 1);
}
