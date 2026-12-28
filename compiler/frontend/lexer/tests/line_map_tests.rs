use saenvar_lexer::{
    LineMap, LineMapError, MAX_COLUMN_CHECKPOINTS, MAX_LINE_COUNT, SourceLocation,
};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

#[test]
fn maps_empty_source_and_eof_after_line_breaks() {
    let empty = LineMap::new("").expect("line map builds");
    assert_eq!(empty.line_count(), 1);
    assert_eq!(empty.location(0), Ok(SourceLocation { line: 1, column: 1 }));

    let trailing_lf = LineMap::new("\n").expect("line map builds");
    assert_eq!(trailing_lf.line_count(), 2);
    assert_eq!(
        trailing_lf.location(1),
        Ok(SourceLocation { line: 2, column: 1 })
    );

    let trailing_crlf = LineMap::new("\r\n").expect("line map builds");
    assert_eq!(trailing_crlf.line_count(), 2);
    assert_eq!(
        trailing_crlf.location(2),
        Ok(SourceLocation { line: 2, column: 1 })
    );
}

#[test]
fn counts_unicode_scalars_and_tabs_as_one_column() {
    let text = "/* café 🐦 */\n\tname";
    let map = LineMap::new(text).expect("line map builds");
    let name_offset = text.find("name").expect("test text contains name");
    assert_eq!(
        map.location(name_offset),
        Ok(SourceLocation { line: 2, column: 2 })
    );
    let after_name = name_offset + "name".len();
    assert_eq!(
        map.location(after_name),
        Ok(SourceLocation { line: 2, column: 6 })
    );
}

#[test]
fn leading_bom_does_not_consume_a_presented_column() {
    let text = "\u{feff}fn main";
    let map = LineMap::new(text).expect("line map builds");
    assert_eq!(map.location(3), Ok(SourceLocation { line: 1, column: 1 }));
    assert_eq!(map.location(5), Ok(SourceLocation { line: 1, column: 3 }));
}

#[test]
fn lf_crlf_and_bare_cr_positions_are_distinct() {
    let lf = LineMap::new("a\nb").expect("line map builds");
    assert_eq!(lf.location(2), Ok(SourceLocation { line: 2, column: 1 }));

    let crlf = LineMap::new("a\r\nb").expect("line map builds");
    assert_eq!(crlf.location(1), Ok(SourceLocation { line: 1, column: 2 }));
    assert_eq!(crlf.location(2), Ok(SourceLocation { line: 1, column: 2 }));
    assert_eq!(crlf.location(3), Ok(SourceLocation { line: 2, column: 1 }));

    let bare_cr = LineMap::new("a\rb").expect("line map builds");
    assert_eq!(
        bare_cr.location(2),
        Ok(SourceLocation { line: 1, column: 3 })
    );
}

#[test]
fn rejects_offsets_past_eof_and_inside_multibyte_scalars() {
    let map = LineMap::new("é").expect("line map builds");
    assert_eq!(map.location(1), Err(LineMapError::NotCharBoundary(1)));
    assert!(matches!(
        map.location(3),
        Err(LineMapError::OutOfBounds { .. })
    ));
}

#[test]
fn line_index_obeys_the_configured_entry_limit() {
    let input = "\n".repeat(MAX_LINE_COUNT);
    let (sender, receiver) = mpsc::sync_channel(1);
    let worker = thread::spawn(move || {
        let result = LineMap::new(&input);
        let _ = sender.send(matches!(
            result,
            Err(LineMapError::TooManyLines {
                limit: MAX_LINE_COUNT
            })
        ));
    });
    assert!(
        receiver
            .recv_timeout(Duration::from_secs(5))
            .expect("bounded line-map input should finish within five seconds")
    );
    worker.join().expect("line-map worker should not panic");
}

#[test]
fn sparse_column_checkpoints_keep_repeated_long_line_queries_bounded() {
    let text = "λ".repeat(200_000);
    let (sender, receiver) = mpsc::sync_channel(1);
    let worker = thread::spawn(move || {
        let Ok(map) = LineMap::new(&text) else {
            let _ = sender.send(false);
            return;
        };
        let mut valid = true;
        for scalar in (0..200_000).step_by(37) {
            match map.location(scalar * 2) {
                Ok(location) if location.column == scalar + 1 => {}
                _ => valid = false,
            }
        }
        let _ = sender.send(valid && MAX_COLUMN_CHECKPOINTS > 200_000);
    });
    assert!(
        receiver
            .recv_timeout(Duration::from_secs(5))
            .expect("long-line lookup should finish within five seconds")
    );
    worker.join().expect("line-map worker should not panic");
}
