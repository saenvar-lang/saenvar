use std::io::Write;

use saenvar_lexer::{Diagnostic, LineMap, Severity, Source, Span};

/// Stable driver diagnostic record. Source-stage diagnostics keep their original type upstream.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DriverDiagnostic {
    pub code: &'static str,
    pub stage: &'static str,
    pub message: String,
    pub span: Option<Span>,
    pub secondary: Vec<(String, Span)>,
    pub rule: Option<DriverRule>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DriverRule {
    ExecutableEntry,
    DuplicateDeclaration,
}

impl DriverRule {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::ExecutableEntry => "SR-EXEC-008",
            Self::DuplicateDeclaration => "SR-SCOPE-003",
        }
    }
}

impl DriverDiagnostic {
    #[must_use]
    pub fn error(
        code: &'static str,
        stage: &'static str,
        message: impl Into<String>,
        span: Option<Span>,
    ) -> Self {
        Self {
            code,
            stage,
            message: message.into(),
            span,
            secondary: Vec::new(),
            rule: None,
        }
    }

    #[must_use]
    pub fn with_rule(mut self, rule: DriverRule) -> Self {
        self.rule = Some(rule);
        self
    }
}

pub fn render_stage(source: &Source, diagnostics: &[Diagnostic], output: &mut impl Write) {
    let line_map = source.text().ok().and_then(|text| LineMap::new(text).ok());
    for diagnostic in diagnostics {
        let severity = match diagnostic.severity {
            Severity::Error => "error",
            Severity::Warning => "warning",
            Severity::Note => "note",
            Severity::Help => "help",
        };
        let _ = writeln!(
            output,
            "{severity}[{}]: {}",
            diagnostic.code.as_str(),
            diagnostic.message
        );
        render_location(source, diagnostic.primary, line_map.as_ref(), output);
        for secondary in &diagnostic.secondary {
            let _ = writeln!(output, "  = {}", secondary.label);
            render_location(source, secondary.span, line_map.as_ref(), output);
        }
    }
}

pub fn render_driver(
    source: Option<&Source>,
    diagnostic: &DriverDiagnostic,
    output: &mut impl Write,
) {
    let _ = writeln!(output, "error[{}]: {}", diagnostic.code, diagnostic.message);
    if let (Some(source), Some(span)) = (source, diagnostic.span) {
        let line_map = source.text().ok().and_then(|text| LineMap::new(text).ok());
        render_location(source, span, line_map.as_ref(), output);
    }
    if let Some(source) = source {
        let line_map = source.text().ok().and_then(|text| LineMap::new(text).ok());
        for (label, span) in &diagnostic.secondary {
            let _ = writeln!(output, "  = {label}");
            render_location(source, *span, line_map.as_ref(), output);
        }
    }
    if let Some(rule) = diagnostic.rule {
        let _ = writeln!(output, "  = rule: {}", rule.as_str());
    }
    let _ = writeln!(output, "  = stage: {}", diagnostic.stage);
}

fn render_location(
    source: &Source,
    span: Span,
    line_map: Option<&LineMap<'_>>,
    output: &mut impl Write,
) {
    if let Some(location) = line_map.and_then(|map| map.location(span.start()).ok()) {
        let _ = writeln!(
            output,
            "  --> {}:{}:{}",
            source.name(),
            location.line,
            location.column
        );
    } else {
        let _ = writeln!(output, "  --> {}:byte {}", source.name(), span.start());
    }
}
