use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use saenvar_lexer::{
    LexFailure, LexOutput, MAX_DIAGNOSTICS, MAX_TOKENS, Source, SourceError, TokenKind, tokenize,
};

fn tokenize_with_timeout(source: Source) -> LexOutput {
    let (sender, receiver) = mpsc::sync_channel(1);
    let worker = thread::spawn(move || {
        let output = tokenize(&source);
        let _ = sender.send(output);
    });
    let output = receiver
        .recv_timeout(Duration::from_secs(5))
        .expect("bounded adversarial input should finish within five seconds");
    worker.join().expect("lexer worker should not panic");
    output
}

#[test]
fn long_identifiers_literals_and_comments_complete_with_bounded_growth() {
    let identifier = "a".repeat(100_000);
    let long_integer = format!("1{}", "0".repeat(100_000));
    let long_comment = format!("/*{}*/x", "λ".repeat(100_000));
    for text in [identifier, long_integer, long_comment] {
        let source = Source::from_bytes("large", text.into_bytes()).expect("under source limit");
        let output = tokenize_with_timeout(source);
        assert!(output.is_complete());
        assert!(output.failure.is_none());
        assert_eq!(
            output.tokens.last().map(|token| token.kind),
            Some(TokenKind::Eof)
        );
    }
}

#[test]
fn many_invalid_characters_stop_at_diagnostic_limit_without_looping() {
    let text = "@".repeat(MAX_DIAGNOSTICS + 1);
    let source = Source::from_bytes("invalid-many", text.into_bytes()).expect("source loads");
    let output = tokenize_with_timeout(source);
    assert_eq!(output.diagnostics.len(), MAX_DIAGNOSTICS);
    assert_eq!(
        output.failure,
        Some(LexFailure::DiagnosticLimit {
            limit: MAX_DIAGNOSTICS
        })
    );
    assert!(!output.is_complete());
}

#[test]
fn token_limit_is_reported_as_resource_failure() {
    let text = "+".repeat(MAX_TOKENS);
    let source = Source::from_bytes("many-tokens", text.into_bytes()).expect("source loads");
    let output = tokenize_with_timeout(source);
    assert_eq!(output.tokens.len(), MAX_TOKENS);
    assert_eq!(
        output.failure,
        Some(LexFailure::TokenLimit { limit: MAX_TOKENS })
    );
    assert!(!output.is_complete());
}

#[test]
fn source_size_limit_is_distinct_from_lexical_diagnostics() {
    let result = Source::from_bytes("too-big", vec![b' '; saenvar_lexer::MAX_SOURCE_BYTES + 1]);
    assert!(matches!(result, Err(SourceError::TooLarge { .. })));
}
