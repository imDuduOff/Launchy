use crate::domain::Severity;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CheckAction {
    Continue,
    StopGracefully,
    StopImmediately,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DecisionPolicy {
    pub minor_errors: u32,
    pub moderate_errors: u32,
    pub critical_errors: u32,
}

impl DecisionPolicy {
    pub fn decide(&mut self, severity: Severity) -> CheckAction {
        match severity {
            Severity::Minor => {
                self.minor_errors = self.minor_errors.saturating_add(1);
                CheckAction::Continue
            }
            Severity::Moderate => {
                self.moderate_errors = self.moderate_errors.saturating_add(1);
                CheckAction::StopGracefully
            }
            Severity::Critical => {
                self.critical_errors = self.critical_errors.saturating_add(1);
                CheckAction::StopImmediately
            }
        }
    }
}
