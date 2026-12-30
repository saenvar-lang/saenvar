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
        let code = escape_terminal_text(diagnostic.code.as_str());
        let message = escape_terminal_text(&diagnostic.message);
        let _ = writeln!(output, "{severity}[{code}]: {message}");
        render_location(source, diagnostic.primary, line_map.as_ref(), output);
        for secondary in &diagnostic.secondary {
            let label = escape_terminal_text(&secondary.label);
            let _ = writeln!(output, "  = {label}");
            render_location(source, secondary.span, line_map.as_ref(), output);
        }
    }
}

pub fn render_driver(
    source: Option<&Source>,
    diagnostic: &DriverDiagnostic,
    output: &mut impl Write,
) {
    let code = escape_terminal_text(diagnostic.code);
    let message = escape_terminal_text(&diagnostic.message);
    let _ = writeln!(output, "error[{code}]: {message}");
    if let Some(span) = diagnostic.span {
        if let Some(source) = source {
            let line_map = source.text().ok().and_then(|text| LineMap::new(text).ok());
            render_location(source, span, line_map.as_ref(), output);
        } else {
            let _ = writeln!(
                output,
                "  --> location unavailable (source text not supplied)"
            );
        }
    }
    for (label, span) in &diagnostic.secondary {
        let label = escape_terminal_text(label);
        let _ = writeln!(output, "  = {label}");
        if let Some(source) = source {
            let line_map = source.text().ok().and_then(|text| LineMap::new(text).ok());
            render_location(source, *span, line_map.as_ref(), output);
        } else {
            let _ = writeln!(
                output,
                "  --> secondary location unavailable (source text not supplied)"
            );
        }
    }
    if let Some(rule) = diagnostic.rule {
        let rule = escape_terminal_text(rule.as_str());
        let _ = writeln!(output, "  = rule: {rule}");
    }
    let stage = escape_terminal_text(diagnostic.stage);
    let _ = writeln!(output, "  = stage: {stage}");
}

fn is_terminal_control(character: char) -> bool {
    let codepoint = character as u32;
    character.is_control()
        || matches!(
            codepoint,
            0x00ad
                | 0x061c
                | 0x06dd
                | 0x070f
                | 0x08e2
                | 0x180e
                | 0x200b..=0x200f
                | 0x2028..=0x202e
                | 0x2060..=0x206f
                | 0xfeff
                | 0xfff9..=0xfffb
                | 0x110bd
                | 0x110cd
                | 0x13430..=0x1343f
                | 0x1bca0..=0x1bca3
                | 0x1d173..=0x1d17a
                | 0xe0001
                | 0xe0020..=0xe007f
        )
}

fn escape_terminal_text(text: &str) -> String {
    let mut escaped = String::with_capacity(text.len());
    for character in text.chars() {
        if is_terminal_control(character) {
            escaped.push_str(&format!("\\u{{{:x}}}", character as u32));
        } else {
            escaped.push(character);
        }
    }
    escaped
}

fn escape_source_excerpt(text: &str) -> String {
    let mut escaped = String::with_capacity(text.len());
    for character in text.chars() {
        if character.is_ascii_graphic() || character == ' ' {
            escaped.push(character);
        } else {
            escaped.push_str(&format!("\\u{{{:x}}}", character as u32));
        }
    }
    escaped
}

fn render_location(
    source: &Source,
    span: Span,
    line_map: Option<&LineMap<'_>>,
    output: &mut impl Write,
) {
    if span.source_id() != source.id() {
        let name = escape_terminal_text(source.name());
        let _ = writeln!(
            output,
            "  --> {name}: location unavailable (span belongs to another source)"
        );
        return;
    }

    let text = match source.text() {
        Ok(text) => text,
        Err(_) => {
            render_byte_location(source, span.start(), "source is not valid UTF-8", output);
            return;
        }
    };
    let Some(line_map) = line_map else {
        render_byte_location(source, span.start(), "line map is unavailable", output);
        return;
    };
    if source.slice(span).is_err() {
        render_byte_location(source, span.start(), "span cannot be displayed", output);
        return;
    }
    let Ok(location) = line_map.location(span.start()) else {
        render_byte_location(
            source,
            span.start(),
            "span start has no scalar location",
            output,
        );
        return;
    };

    let name = escape_terminal_text(source.name());
    let _ = writeln!(output, "  --> {name}:{}:{}", location.line, location.column);
    if !render_source_excerpt(text, line_map, span, location, output) {
        let _ = writeln!(output, "  = source excerpt unavailable");
    }
}

const MAX_SOURCE_EXCERPT_SCALARS: usize = 160;
const MAX_MARKER_SCALARS: usize = 80;

fn render_byte_location(source: &Source, offset: usize, reason: &str, output: &mut impl Write) {
    let name = escape_terminal_text(source.name());
    let reason = escape_terminal_text(reason);
    let _ = writeln!(output, "  --> {name}:byte {offset}");
    let _ = writeln!(output, "  = source excerpt unavailable: {reason}");
}

fn render_source_excerpt(
    text: &str,
    line_map: &LineMap<'_>,
    span: Span,
    location: saenvar_lexer::SourceLocation,
    output: &mut impl Write,
) -> bool {
    let Some(line_start) = line_map.line_start(location.line) else {
        return false;
    };
    let line_start = if location.line == 1 && text.starts_with('\u{feff}') {
        line_start.saturating_add(3)
    } else {
        line_start
    };
    if span.start() < line_start {
        return false;
    }

    let bytes = text.as_bytes();
    let line_end = bytes
        .get(line_start..)
        .and_then(|tail| tail.iter().position(|byte| *byte == b'\n'))
        .map_or(text.len(), |relative_end| line_start + relative_end);
    let content_end = if line_end > line_start && bytes.get(line_end - 1) == Some(&b'\r') {
        line_end - 1
    } else {
        line_end
    };
    let Some(line) = text.get(line_start..content_end) else {
        return false;
    };
    if line.chars().count() > MAX_SOURCE_EXCERPT_SCALARS {
        let _ = writeln!(
            output,
            "  = source excerpt omitted (line exceeds {MAX_SOURCE_EXCERPT_SCALARS} Unicode scalars)"
        );
        return true;
    }
    let line_number_width = location.line.to_string().len();
    let displayed_line = escape_source_excerpt(line);

    let _ = writeln!(output, "   |");
    let _ = writeln!(
        output,
        "  {:>line_number_width$} | {displayed_line}",
        location.line
    );

    if !line
        .chars()
        .all(|character| character.is_ascii_graphic() || character == ' ')
    {
        let _ = writeln!(
            output,
            "  = source indicator omitted (tab, non-ASCII, or terminal-sensitive text; location uses Unicode-scalar columns)"
        );
        return true;
    }

    let marker_start = span.start().saturating_sub(line_start);
    let marker_end = span.end().min(content_end);
    let marker_width = marker_end
        .saturating_sub(span.start())
        .clamp(1, MAX_MARKER_SCALARS);
    let _ = writeln!(
        output,
        "  {:line_number_width$} | {}{}",
        "",
        " ".repeat(marker_start),
        "^".repeat(marker_width)
    );
    true
}

#[cfg(test)]
mod tests {
    use saenvar_lexer::{Diagnostic, DiagnosticCode, SecondaryLocation, Severity, Source};

    use super::{DriverDiagnostic, render_driver, render_stage};

    fn render_one(source: &Source, span: saenvar_lexer::Span) -> String {
        let mut output = Vec::new();
        render_driver(
            Some(source),
            &DriverDiagnostic::error("SAEN-TEST-001", "test", "probe", Some(span)),
            &mut output,
        );
        String::from_utf8(output).unwrap()
    }

    #[test]
    fn renders_severity_source_excerpt_and_secondary_location() {
        let text = "let value = true;\n";
        let source = Source::from_bytes("example.saen", text.as_bytes().to_vec()).unwrap();
        let primary_start = text.find("true").unwrap();
        let primary = source.span(primary_start, primary_start + 4).unwrap();
        let secondary_start = text.find("value").unwrap();
        let secondary = source.span(secondary_start, secondary_start + 5).unwrap();
        let mut diagnostic = Diagnostic::error(
            DiagnosticCode::ExpectedParserConstruct,
            "expected a supported declaration",
            primary,
            "SR-SYN-001",
        );
        diagnostic.severity = Severity::Warning;
        diagnostic.secondary.push(SecondaryLocation {
            label: "related declaration".to_owned(),
            span: secondary,
        });
        let second = Diagnostic::error(
            DiagnosticCode::UnexpectedParserSequence,
            "unexpected token after declaration",
            secondary,
            "SR-SYN-001",
        );

        let mut output = Vec::new();
        render_stage(&source, &[diagnostic, second], &mut output);
        let output = String::from_utf8(output).unwrap();
        assert!(output.contains("warning[SAEN-PAR-001]"));
        assert!(output.contains("error[SAEN-PAR-002]"));
        assert!(output.contains("example.saen:1:"));
        assert!(output.contains("1 | let value = true;"));
        assert!(output.contains("related declaration"));
        assert_eq!(output.matches("1 | let value = true;").count(), 3);
        assert!(
            output.find("warning[SAEN-PAR-001]").unwrap()
                < output.find("error[SAEN-PAR-002]").unwrap()
        );
    }

    #[test]
    fn renders_zero_width_eof_span_without_panicking() {
        let source = Source::from_bytes("eof.saen", b"fn broken(".to_vec()).unwrap();
        let mut output = Vec::new();
        render_driver(
            Some(&source),
            &DriverDiagnostic::error(
                "SAEN-PAR-001",
                "parsing",
                "expected a closing delimiter",
                Some(source.eof_span()),
            ),
            &mut output,
        );
        let output = String::from_utf8(output).unwrap();
        assert!(output.contains("error[SAEN-PAR-001]"));
        assert!(output.contains("eof.saen:1:11"));
        assert!(output.contains("1 | fn broken("));
        assert!(output.contains('^'));
    }

    #[test]
    fn rejects_foreign_source_spans_as_locations() {
        let source = Source::from_bytes("current.saen", b"abc".to_vec()).unwrap();
        let other = Source::from_bytes("other.saen", b"xyz".to_vec()).unwrap();
        let foreign_span = other.span(1, 2).unwrap();
        let diagnostic = Diagnostic::error(
            DiagnosticCode::UnexpectedParserSequence,
            "unexpected token",
            foreign_span,
            "SR-SYN-001",
        );
        let mut output = Vec::new();
        render_stage(&source, &[diagnostic], &mut output);
        let output = String::from_utf8(output).unwrap();
        assert!(output.contains("error[SAEN-PAR-002]"));
        assert!(output.contains("current.saen: location unavailable"));
        assert!(!output.contains("current.saen:1:2"));
    }

    #[test]
    fn invalid_utf8_keeps_diagnostic_and_raw_byte_fallback() {
        let source = Source::from_bytes("invalid.saen", vec![b'a', 0xff]).unwrap();
        let span = source.span(1, 2).unwrap();
        let diagnostic = Diagnostic::error(
            DiagnosticCode::InvalidSource,
            "invalid UTF-8 byte",
            span,
            "SR-LEX-001",
        );
        let mut output = Vec::new();
        render_stage(&source, &[diagnostic], &mut output);
        let output = String::from_utf8(output).unwrap();
        assert!(output.contains("error[SAEN-LEX-001]"));
        assert!(output.contains("invalid.saen:byte 1"));
        assert!(output.contains("source excerpt unavailable"));
    }

    #[test]
    fn uses_unicode_scalar_columns_with_tabs_and_bounds_long_excerpts() {
        let text = "é\tbad";
        let source = Source::from_bytes("unicode.saen", text.as_bytes().to_vec()).unwrap();
        let span = source.span(3, 6).unwrap();
        let diagnostic = Diagnostic::error(
            DiagnosticCode::UnexpectedParserSequence,
            "unexpected token",
            span,
            "SR-SYN-001",
        );
        let mut output = Vec::new();
        render_stage(&source, &[diagnostic], &mut output);
        let output = String::from_utf8(output).unwrap();
        assert!(output.contains("unicode.saen:1:3"));
        assert!(output.contains(r"1 | \u{e9}\u{9}bad"));
        assert!(output.contains("source indicator omitted"));
        assert!(!output.contains('^'));

        let text = "界bad";
        let source = Source::from_bytes("wide.saen", text.as_bytes().to_vec()).unwrap();
        let span = source.span("界".len(), text.len()).unwrap();
        let diagnostic = Diagnostic::error(
            DiagnosticCode::UnexpectedParserSequence,
            "unexpected token",
            span,
            "SR-SYN-001",
        );
        let mut output = Vec::new();
        render_stage(&source, &[diagnostic], &mut output);
        let output = String::from_utf8(output).unwrap();
        assert!(output.contains("wide.saen:1:2"));
        assert!(output.contains(r"1 | \u{754c}bad"));
        assert!(output.contains("source indicator omitted"));
        assert!(!output.contains('^'));

        let long = "x".repeat(161);
        let source = Source::from_bytes("long.saen", long.as_bytes().to_vec()).unwrap();
        let span = source.span(160, 161).unwrap();
        let diagnostic = Diagnostic::error(
            DiagnosticCode::UnexpectedParserSequence,
            "unexpected token",
            span,
            "SR-SYN-001",
        );
        let mut output = Vec::new();
        render_stage(&source, &[diagnostic], &mut output);
        let output = String::from_utf8(output).unwrap();
        assert!(output.contains("error[SAEN-PAR-002]"));
        assert!(output.contains("source excerpt omitted"));
        assert!(!output.contains(&long));
    }

    #[test]
    fn aligns_complete_ascii_gutters_and_carets() {
        let source = Source::from_bytes("one.saen", b"abc".to_vec()).unwrap();
        let first_character = source.span(0, 1).unwrap();
        assert_eq!(
            render_one(&source, first_character),
            concat!(
                "error[SAEN-TEST-001]: probe\n",
                "  --> one.saen:1:1\n",
                "   |\n",
                "  1 | abc\n",
                "    | ^\n",
                "  = stage: test\n"
            )
        );

        let zero_width = source.span(1, 1).unwrap();
        assert_eq!(
            render_one(&source, zero_width),
            concat!(
                "error[SAEN-TEST-001]: probe\n",
                "  --> one.saen:1:2\n",
                "   |\n",
                "  1 | abc\n",
                "    |  ^\n",
                "  = stage: test\n"
            )
        );

        let source = Source::from_bytes("after.saen", b"abcXYZ".to_vec()).unwrap();
        let after_ascii = source.span(3, 6).unwrap();
        assert_eq!(
            render_one(&source, after_ascii),
            concat!(
                "error[SAEN-TEST-001]: probe\n",
                "  --> after.saen:1:4\n",
                "   |\n",
                "  1 | abcXYZ\n",
                "    |    ^^^\n",
                "  = stage: test\n"
            )
        );

        let text = format!("{}value", "\n".repeat(11));
        let source = Source::from_bytes("twelve.saen", text.into_bytes()).unwrap();
        let first_character = source.span(11, 12).unwrap();
        assert_eq!(
            render_one(&source, first_character),
            concat!(
                "error[SAEN-TEST-001]: probe\n",
                "  --> twelve.saen:12:1\n",
                "   |\n",
                "  12 | value\n",
                "     | ^\n",
                "  = stage: test\n"
            )
        );

        let source = Source::from_bytes("eof.saen", b"abc".to_vec()).unwrap();
        assert_eq!(
            render_one(&source, source.eof_span()),
            concat!(
                "error[SAEN-TEST-001]: probe\n",
                "  --> eof.saen:1:4\n",
                "   |\n",
                "  1 | abc\n",
                "    |    ^\n",
                "  = stage: test\n"
            )
        );
    }

    #[test]
    fn escapes_terminal_controls_in_driver_fields_source_names_and_excerpt() {
        let source = Source::from_bytes("name\u{1b}source", b"a\x1b[31mb".to_vec()).unwrap();
        let span = source.span(1, 2).unwrap();
        let mut diagnostic = DriverDiagnostic::error(
            "SAEN-DRV-\u{1b}[31m",
            "stage\r\nnext",
            "message\u{1b}[2J\u{202e}tail",
            Some(span),
        );
        diagnostic
            .secondary
            .push(("label\u{9b}[2J".to_owned(), span));

        let mut output = Vec::new();
        render_driver(Some(&source), &diagnostic, &mut output);
        let output = String::from_utf8(output).unwrap();
        let expected = concat!(
            r"error[SAEN-DRV-\u{1b}[31m]: message\u{1b}[2J\u{202e}tail",
            "\n",
            r"  --> name\u{1b}source:1:2",
            "\n",
            "   |\n",
            r"  1 | a\u{1b}[31mb",
            "\n",
            "  = source indicator omitted (tab, non-ASCII, or terminal-sensitive text; location uses Unicode-scalar columns)\n",
            r"  = label\u{9b}[2J",
            "\n",
            r"  --> name\u{1b}source:1:2",
            "\n",
            "   |\n",
            r"  1 | a\u{1b}[31mb",
            "\n",
            "  = source indicator omitted (tab, non-ASCII, or terminal-sensitive text; location uses Unicode-scalar columns)\n",
            r"  = stage: stage\u{d}\u{a}next",
            "\n"
        );
        assert_eq!(output, expected);
        assert!(!output.contains('\u{1b}'));
        assert!(!output.contains('\u{9b}'));
        assert!(!output.contains('\u{202e}'));
    }

    #[test]
    fn escapes_terminal_controls_in_frontend_messages() {
        let source = Source::from_bytes("frontend.saen", b"x".to_vec()).unwrap();
        let span = source.span(0, 1).unwrap();
        let mut diagnostic = Diagnostic::error(
            DiagnosticCode::InvalidSource,
            "message\u{1b}[31m\nnext",
            span,
            "SR-LEX-001",
        );
        diagnostic.secondary.push(SecondaryLocation {
            label: "secondary\u{1b}label".to_owned(),
            span,
        });
        let mut output = Vec::new();
        render_stage(&source, &[diagnostic], &mut output);
        assert_eq!(
            String::from_utf8(output).unwrap(),
            concat!(
                "error[SAEN-LEX-001]: message\\u{1b}[31m\\u{a}next\n",
                "  --> frontend.saen:1:1\n",
                "   |\n",
                "  1 | x\n",
                "    | ^\n",
                "  = secondary\\u{1b}label\n",
                "  --> frontend.saen:1:1\n",
                "   |\n",
                "  1 | x\n",
                "    | ^\n"
            )
        );
    }

    #[test]
    fn keeps_driver_diagnostic_when_source_is_absent() {
        let mut output = Vec::new();
        render_driver(
            None,
            &DriverDiagnostic::error("SAEN-DRV-002", "source loading", "cannot read source", None),
            &mut output,
        );
        let output = String::from_utf8(output).unwrap();
        assert!(output.contains("error[SAEN-DRV-002]: cannot read source"));
        assert!(output.contains("stage: source loading"));
        assert!(!output.contains("  -->"));
    }

    #[test]
    fn preserves_and_sanitizes_primary_and_secondary_labels_without_source() {
        let source = Source::from_bytes("unavailable.saen", b"x".to_vec()).unwrap();
        let span = source.span(0, 1).unwrap();
        let mut diagnostic = DriverDiagnostic::error(
            "SAEN-DRV-002",
            "source loading",
            "cannot read source",
            Some(span),
        );
        diagnostic
            .secondary
            .push(("related\u{1b}\nname".to_owned(), span));

        let mut output = Vec::new();
        render_driver(None, &diagnostic, &mut output);
        let output = String::from_utf8(output).unwrap();
        assert_eq!(
            output,
            concat!(
                "error[SAEN-DRV-002]: cannot read source\n",
                "  --> location unavailable (source text not supplied)\n",
                "  = related\\u{1b}\\u{a}name\n",
                "  --> secondary location unavailable (source text not supplied)\n",
                "  = stage: source loading\n"
            )
        );
        assert!(!output.contains('\u{1b}'));
    }
}
