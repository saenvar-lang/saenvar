use crate::source::MAX_SOURCE_BYTES;

/// Maximum number of stored line starts in one line map.
pub const MAX_LINE_COUNT: usize = 1_000_000;
/// Maximum sparse column checkpoints in one line map.
pub const MAX_COLUMN_CHECKPOINTS: usize = 1_100_000;
const COLUMN_CHECKPOINT_STRIDE_BYTES: usize = 256;

/// One-based line and Unicode-scalar column.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SourceLocation {
    /// One-based source line.
    pub line: usize,
    /// One-based Unicode scalar column; tabs count as one.
    pub column: usize,
}

/// Failure to create or query a line map.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LineMapError {
    /// The text exceeds the accepted source size.
    SourceTooLarge,
    /// More lines were found than the line-map resource limit allows.
    TooManyLines { limit: usize },
    /// More sparse column checkpoints were needed than the resource limit allows.
    TooManyCheckpoints { limit: usize },
    /// The line-start index could not be allocated.
    Allocation,
    /// The byte offset is beyond the source text.
    OutOfBounds { offset: usize, source_len: usize },
    /// The byte offset splits a UTF-8 scalar.
    NotCharBoundary(usize),
}

/// Byte-offset index with scalar-count presentation columns.
#[derive(Debug)]
pub struct LineMap<'a> {
    text: &'a str,
    line_starts: Vec<usize>,
    column_checkpoints: Vec<ColumnCheckpoint>,
}

#[derive(Clone, Copy, Debug)]
struct ColumnCheckpoint {
    offset: usize,
    column: usize,
}

impl<'a> LineMap<'a> {
    /// Builds an index over validated UTF-8 text without normalizing it.
    pub fn new(text: &'a str) -> Result<Self, LineMapError> {
        if text.len() > MAX_SOURCE_BYTES {
            return Err(LineMapError::SourceTooLarge);
        }
        let bytes = text.as_bytes();
        let has_leading_bom = text.starts_with('\u{feff}');
        let mut line_starts = Vec::new();
        line_starts
            .try_reserve(1)
            .map_err(|_| LineMapError::Allocation)?;
        line_starts.push(0);
        let mut column_checkpoints = Vec::new();
        column_checkpoints
            .try_reserve(1)
            .map_err(|_| LineMapError::Allocation)?;
        column_checkpoints.push(ColumnCheckpoint {
            offset: 0,
            column: 1,
        });

        let mut cursor = if has_leading_bom { 3 } else { 0 };
        let mut column = 1;
        let mut last_checkpoint = cursor;
        if has_leading_bom {
            push_checkpoint(&mut column_checkpoints, cursor, column)?;
        }
        while cursor < bytes.len() {
            if bytes[cursor] == b'\r' && bytes.get(cursor + 1) == Some(&b'\n') {
                cursor += 2;
                if line_starts.len() >= MAX_LINE_COUNT {
                    return Err(LineMapError::TooManyLines {
                        limit: MAX_LINE_COUNT,
                    });
                }
                line_starts
                    .try_reserve(1)
                    .map_err(|_| LineMapError::Allocation)?;
                line_starts.push(cursor);
                push_checkpoint(&mut column_checkpoints, cursor, 1)?;
                column = 1;
                last_checkpoint = cursor;
            } else if bytes[cursor] == b'\n' {
                cursor += 1;
                if line_starts.len() >= MAX_LINE_COUNT {
                    return Err(LineMapError::TooManyLines {
                        limit: MAX_LINE_COUNT,
                    });
                }
                line_starts
                    .try_reserve(1)
                    .map_err(|_| LineMapError::Allocation)?;
                line_starts.push(cursor);
                push_checkpoint(&mut column_checkpoints, cursor, 1)?;
                column = 1;
                last_checkpoint = cursor;
            } else {
                let scalar_len = text
                    .get(cursor..)
                    .and_then(|suffix| suffix.chars().next())
                    .map_or(1, char::len_utf8);
                cursor += scalar_len;
                column += 1;
                if cursor - last_checkpoint >= COLUMN_CHECKPOINT_STRIDE_BYTES {
                    push_checkpoint(&mut column_checkpoints, cursor, column)?;
                    last_checkpoint = cursor;
                }
            }
        }
        Ok(Self {
            text,
            line_starts,
            column_checkpoints,
        })
    }

    /// Number of lines, including a final empty line after a line terminator.
    #[must_use]
    pub fn line_count(&self) -> usize {
        self.line_starts.len()
    }

    /// Maps a UTF-8 boundary offset to one-based line and scalar column.
    pub fn location(&self, offset: usize) -> Result<SourceLocation, LineMapError> {
        if offset > self.text.len() {
            return Err(LineMapError::OutOfBounds {
                offset,
                source_len: self.text.len(),
            });
        }
        if !self.text.is_char_boundary(offset) {
            return Err(LineMapError::NotCharBoundary(offset));
        }
        let line_index = self.line_starts.partition_point(|start| *start <= offset) - 1;
        let line_start = self.line_starts[line_index];
        let checkpoint_index = self
            .column_checkpoints
            .partition_point(|checkpoint| checkpoint.offset <= offset)
            .saturating_sub(1);
        let checkpoint = self.column_checkpoints[checkpoint_index];
        let mut visible_end = offset;

        // CRLF is one line break; neither byte contributes to the prior column.
        if visible_end > line_start
            && self.text.as_bytes().get(visible_end - 1) == Some(&b'\r')
            && self.text.as_bytes().get(visible_end) == Some(&b'\n')
        {
            visible_end -= 1;
        }
        let prefix = self
            .text
            .get(checkpoint.offset..visible_end)
            .ok_or(LineMapError::NotCharBoundary(offset))?;
        Ok(SourceLocation {
            line: line_index + 1,
            column: checkpoint.column + prefix.chars().count(),
        })
    }

    /// Byte offset at the start of a one-based line, if that line exists.
    #[must_use]
    pub fn line_start(&self, one_based_line: usize) -> Option<usize> {
        one_based_line
            .checked_sub(1)
            .and_then(|index| self.line_starts.get(index).copied())
    }
}

fn push_checkpoint(
    checkpoints: &mut Vec<ColumnCheckpoint>,
    offset: usize,
    column: usize,
) -> Result<(), LineMapError> {
    if checkpoints.len() >= MAX_COLUMN_CHECKPOINTS {
        return Err(LineMapError::TooManyCheckpoints {
            limit: MAX_COLUMN_CHECKPOINTS,
        });
    }
    checkpoints
        .try_reserve(1)
        .map_err(|_| LineMapError::Allocation)?;
    checkpoints.push(ColumnCheckpoint { offset, column });
    Ok(())
}
