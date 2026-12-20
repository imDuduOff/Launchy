use launchy::domain::Severity;
use launchy::gamecheck::classifier::{classify_output, ErrorCategory};

#[test]
fn classifies_minor_warning() {
    let classification = classify_output("warning: optional audio device missing").unwrap();
    assert_eq!(classification.severity, Severity::Minor);
    assert_eq!(classification.category, ErrorCategory::Audio);
}

#[test]
fn classifies_moderate_error() {
    let classification = classify_output("error: failed to initialize renderer").unwrap();
    assert_eq!(classification.severity, Severity::Moderate);
    assert_eq!(classification.category, ErrorCategory::Graphics);
}

#[test]
fn classifies_critical_system_error() {
    let classification = classify_output("Kernel panic - not syncing").unwrap();
    assert_eq!(classification.severity, Severity::Critical);
    assert_eq!(classification.category, ErrorCategory::System);
}

#[test]
fn ignores_negated_errors() {
    assert!(classify_output("0 errors, 0 warnings").is_none());
    assert!(classify_output("no error detected").is_none());
}
