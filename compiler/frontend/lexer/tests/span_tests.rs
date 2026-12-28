use saenvar_lexer::{Source, Span, SpanError};

#[test]
fn spans_are_half_open_checked_and_allow_empty_eof_ranges() {
    let source = Source::from_bytes("span", b"abc".to_vec()).expect("source loads");
    let span = source.span(1, 3).expect("range is in bounds");
    assert_eq!((span.start(), span.end(), span.len()), (1, 3, 2));
    assert!(!span.is_empty());

    let empty = source.span(2, 2).expect("empty span is allowed");
    assert!(empty.is_empty());
    let eof = source.eof_span();
    assert_eq!((eof.start(), eof.end()), (3, 3));

    assert!(matches!(source.span(2, 1), Err(SpanError::Reversed { .. })));
    assert!(matches!(
        source.span(0, 4),
        Err(SpanError::OutOfBounds { .. })
    ));
}

#[test]
fn spans_reject_cross_source_combination() {
    let first = Source::from_bytes("first", b"a".to_vec()).expect("source loads");
    let second = Source::from_bytes("second", b"b".to_vec()).expect("source loads");
    let left = first.span(0, 1).expect("span is valid");
    let right = second.span(0, 1).expect("span is valid");
    assert!(matches!(
        left.cover(right),
        Err(SpanError::DifferentSources { .. })
    ));
    assert!(Span::new(first.id(), 0, 2, 1).is_err());
}
