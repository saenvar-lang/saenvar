use std::io::{Cursor, Error, ErrorKind, Read};

use saenvar_lexer::{MAX_SOURCE_BYTES, Source, SourceError};

struct FailingReader;

impl Read for FailingReader {
    fn read(&mut self, _buffer: &mut [u8]) -> std::io::Result<usize> {
        Err(Error::new(
            ErrorKind::PermissionDenied,
            "fixture read failure",
        ))
    }
}

#[test]
fn preserves_original_bytes_and_validates_utf8_strictly() {
    let raw = vec![0xef, 0xbb, 0xbf, b'f', b'n'];
    let source = Source::from_bytes("memory.saen", raw.clone()).expect("source loads");
    assert_eq!(source.bytes(), raw);
    assert_eq!(source.text().expect("BOM is valid UTF-8"), "\u{feff}fn");
    assert_eq!(source.utf8_issue(), None);

    let invalid = Source::from_bytes("invalid.saen", vec![b'a', 0xff, b'b'])
        .expect("invalid encoding is retained for a source diagnostic");
    assert_eq!(invalid.bytes(), [b'a', 0xff, b'b']);
    let issue = invalid.utf8_issue().expect("invalid byte is identified");
    assert_eq!(issue.valid_up_to, 1);
    assert_eq!(issue.error_len, Some(1));
    assert_eq!(invalid.text(), Err(issue));
}

#[test]
fn source_reader_handles_empty_and_bounded_inputs() {
    let empty = Source::from_reader("empty.saen", Cursor::new(Vec::<u8>::new()))
        .expect("empty reader is valid");
    assert!(empty.is_empty());

    let too_large = vec![b'x'; MAX_SOURCE_BYTES + 1];
    let error = Source::from_bytes("large.saen", too_large).expect_err("limit is enforced");
    assert!(matches!(error, SourceError::TooLarge { .. }));
}

#[test]
fn reader_failure_is_not_reported_as_invalid_source() {
    let error = Source::from_reader("unreadable", FailingReader).expect_err("read fails");
    assert!(matches!(error, SourceError::Read { kind, .. } if kind == ErrorKind::PermissionDenied));
}

#[test]
fn source_access_checks_identity_bounds_and_utf8_boundaries() {
    let left = Source::from_bytes("left", "éx".as_bytes().to_vec()).expect("source loads");
    let right = Source::from_bytes("right", b"x".to_vec()).expect("source loads");

    let first_scalar = left.span(0, 2).expect("valid UTF-8 span");
    assert_eq!(left.slice(first_scalar).expect("slice works"), "é");
    let split_scalar = left.span(1, 2).expect("byte span itself is representable");
    assert!(left.slice(split_scalar).is_err());
    assert!(left.slice(right.eof_span()).is_err());
    assert!(left.span(0, left.len() + 1).is_err());
}
