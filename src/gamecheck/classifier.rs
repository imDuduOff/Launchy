use crate::domain::Severity;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorCategory {
    System,
    Graphics,
    Audio,
    Input,
    Network,
    Storage,
    Process,
    General,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Classification {
    pub severity: Severity,
    pub category: ErrorCategory,
    pub message: String,
}

pub fn classify_output(line: &str) -> Option<Classification> {
    let message = line.trim();
    if message.is_empty() || is_negated(message) {
        return None;
    }
    let lower = message.to_lowercase();
    let severity = if contains_any(&lower, &critical_patterns()) {
        Severity::Critical
    } else if contains_any(&lower, &moderate_patterns()) {
        Severity::Moderate
    } else if contains_any(&lower, &minor_patterns()) {
        Severity::Minor
    } else {
        return None;
    };
    Some(Classification {
        severity,
        category: categorize(&lower),
        message: message.to_string(),
    })
}

fn categorize(lower: &str) -> ErrorCategory {
    if contains_any(
        lower,
        &[
            "kernel",
            "ntoskrnl",
            "hal.dll",
            "win32k",
            "bootmgr",
            "bsod",
            "blue screen",
            "stop code",
        ],
    ) {
        ErrorCategory::System
    } else if contains_any(
        lower,
        &[
            "gpu",
            "directx",
            "vulkan",
            "opengl",
            "texture",
            "shader",
            "graphics",
            "renderer",
            "framebuffer",
        ],
    ) {
        ErrorCategory::Graphics
    } else if contains_any(lower, &["audio", "sound", "speaker", "microphone"]) {
        ErrorCategory::Audio
    } else if contains_any(
        lower,
        &["network", "connection", "timeout", "https", "download"],
    ) {
        ErrorCategory::Network
    } else if contains_any(
        lower,
        &["disk", "file system", "no space", "storage", "read-only"],
    ) {
        ErrorCategory::Storage
    } else if contains_any(lower, &["input", "controller", "keyboard", "mouse"]) {
        ErrorCategory::Input
    } else if contains_any(
        lower,
        &["exception", "segfault", "segmentation", "crash", "abort"],
    ) {
        ErrorCategory::Process
    } else {
        ErrorCategory::General
    }
}

fn is_negated(lower: &str) -> bool {
    let lower = lower.to_lowercase();
    lower.contains("0 error")
        || lower.contains("no error")
        || lower.contains("0 warning")
        || lower.contains("no warning")
        || lower.contains("errors: 0")
        || lower.contains("warnings: 0")
}

fn contains_any(value: &str, patterns: &[&str]) -> bool {
    patterns.iter().any(|pattern| value.contains(pattern))
}

fn critical_patterns() -> Vec<&'static str> {
    vec![
        "kernel panic",
        "blue screen",
        "bsod",
        "stop code",
        "ntoskrnl",
        "hal.dll",
        "win32kfull",
        "kmode_exception_not_handled",
        "fatal system error",
        "registry corruption",
        "bootmgr is missing",
        "file system corruption",
        "critical process died",
    ]
}

fn moderate_patterns() -> Vec<&'static str> {
    vec![
        "error",
        "failed",
        "failure",
        "exception",
        "segfault",
        "segmentation fault",
        "access denied",
        "permission denied",
        "disk full",
        "no space left",
        "unhandled",
        "crashed",
        "aborted",
    ]
}

fn minor_patterns() -> Vec<&'static str> {
    vec![
        "warning",
        "deprecated",
        "missing optional",
        "fallback",
        "ignored",
    ]
}
