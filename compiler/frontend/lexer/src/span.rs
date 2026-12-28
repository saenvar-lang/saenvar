use crate::source::SourceId;

/// Half-open byte range tied to one source identity.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct Span {
    source_id: SourceId,
    start: usize,
    end: usize,
}

/// Failure to construct or combine source spans.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SpanError {
    /// The start offset follows the end offset.
    Reversed { start: usize, end: usize },
    /// An endpoint is outside the source byte buffer.
    OutOfBounds { offset: usize, source_len: usize },
    /// Spans belong to different source units.
    DifferentSources { left: SourceId, right: SourceId },
}

impl Span {
    /// Constructs a span after checking ordering and buffer bounds.
    pub fn new(
        source_id: SourceId,
        start: usize,
        end: usize,
        source_len: usize,
    ) -> Result<Self, SpanError> {
        if start > end {
            return Err(SpanError::Reversed { start, end });
        }
        if start > source_len {
            return Err(SpanError::OutOfBounds {
                offset: start,
                source_len,
            });
        }
        if end > source_len {
            return Err(SpanError::OutOfBounds {
                offset: end,
                source_len,
            });
        }
        Ok(Self {
            source_id,
            start,
            end,
        })
    }

    /// Creates an EOF span. Callers obtain `byte_len` from its source.
    #[must_use]
    pub(crate) const fn eof(source_id: SourceId, byte_len: usize) -> Self {
        Self {
            source_id,
            start: byte_len,
            end: byte_len,
        }
    }

    /// Source identity associated with this range.
    #[must_use]
    pub const fn source_id(self) -> SourceId {
        self.source_id
    }

    /// Inclusive start byte offset.
    #[must_use]
    pub const fn start(self) -> usize {
        self.start
    }

    /// Exclusive end byte offset.
    #[must_use]
    pub const fn end(self) -> usize {
        self.end
    }

    /// Number of covered bytes.
    #[must_use]
    pub const fn len(self) -> usize {
        self.end - self.start
    }

    /// Whether the range is empty.
    #[must_use]
    pub const fn is_empty(self) -> bool {
        self.start == self.end
    }

    /// Returns the minimal span covering both ranges from one source.
    pub fn cover(self, other: Self) -> Result<Self, SpanError> {
        if self.source_id != other.source_id {
            return Err(SpanError::DifferentSources {
                left: self.source_id,
                right: other.source_id,
            });
        }
        Ok(Self {
            source_id: self.source_id,
            start: self.start.min(other.start),
            end: self.end.max(other.end),
        })
    }
}
