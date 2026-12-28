use std::fs::File;
use std::io::{self, Read};
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};

use crate::span::{Span, SpanError};

/// Largest source accepted by the initial lexer API (16 MiB).
pub const MAX_SOURCE_BYTES: usize = 16 * 1024 * 1024;
const READ_CHUNK_BYTES: usize = 8 * 1024;
static NEXT_SOURCE_ID: AtomicU64 = AtomicU64::new(1);

/// Stable identity assigned to one in-memory source unit.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct SourceId(u64);

impl SourceId {
    /// Numeric identity for logs and API consumers.
    #[must_use]
    pub const fn value(self) -> u64 {
        self.0
    }
}

/// Information about the first invalid UTF-8 sequence.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Utf8Issue {
    /// Offset of the first byte which cannot be decoded.
    pub valid_up_to: usize,
    /// Invalid sequence length when Rust can determine it.
    pub error_len: Option<usize>,
}

/// Source loading and resource failures, separate from lexical diagnostics.
#[derive(Debug)]
pub enum SourceError {
    /// The source exceeded the configured byte limit.
    TooLarge {
        limit: usize,
        actual_at_least: usize,
    },
    /// The process exhausted the source identity space.
    IdentityExhausted,
    /// A reader or file operation failed.
    Read {
        kind: io::ErrorKind,
        message: String,
    },
    /// The source byte buffer could not grow within available resources.
    Allocation,
}

/// Immutable source bytes. Invalid UTF-8 is retained and reported by `utf8_issue`.
#[derive(Debug)]
pub struct Source {
    id: SourceId,
    name: String,
    bytes: Vec<u8>,
    utf8_issue: Option<Utf8Issue>,
}

impl Source {
    /// Takes ownership of source bytes without lossy decoding or normalization.
    pub fn from_bytes(name: impl Into<String>, bytes: Vec<u8>) -> Result<Self, SourceError> {
        if bytes.len() > MAX_SOURCE_BYTES {
            return Err(SourceError::TooLarge {
                limit: MAX_SOURCE_BYTES,
                actual_at_least: bytes.len(),
            });
        }
        let id = next_source_id()?;
        let utf8_issue = std::str::from_utf8(&bytes).err().map(|error| Utf8Issue {
            valid_up_to: error.valid_up_to(),
            error_len: error.error_len(),
        });
        Ok(Self {
            id,
            name: name.into(),
            bytes,
            utf8_issue,
        })
    }

    /// Reads at most `MAX_SOURCE_BYTES + 1` bytes from an arbitrary reader.
    pub fn from_reader(
        name: impl Into<String>,
        mut reader: impl Read,
    ) -> Result<Self, SourceError> {
        let mut bytes = Vec::new();
        let mut chunk = [0_u8; READ_CHUNK_BYTES];
        loop {
            let count = match reader.read(&mut chunk) {
                Ok(count) => count,
                Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
                Err(error) => {
                    return Err(SourceError::Read {
                        kind: error.kind(),
                        message: error.to_string(),
                    });
                }
            };
            if count == 0 {
                break;
            }
            let next_len = bytes
                .len()
                .checked_add(count)
                .ok_or(SourceError::TooLarge {
                    limit: MAX_SOURCE_BYTES,
                    actual_at_least: usize::MAX,
                })?;
            if next_len > MAX_SOURCE_BYTES {
                return Err(SourceError::TooLarge {
                    limit: MAX_SOURCE_BYTES,
                    actual_at_least: next_len,
                });
            }
            bytes
                .try_reserve(count)
                .map_err(|_| SourceError::Allocation)?;
            bytes.extend_from_slice(&chunk[..count]);
        }
        Self::from_bytes(name, bytes)
    }

    /// Opens and reads one source file using the same bounded reader path.
    pub fn from_file(path: impl AsRef<Path>) -> Result<Self, SourceError> {
        let path = path.as_ref();
        let file = File::open(path).map_err(|error| SourceError::Read {
            kind: error.kind(),
            message: error.to_string(),
        })?;
        Self::from_reader(path.display().to_string(), file)
    }

    /// Source identity.
    #[must_use]
    pub const fn id(&self) -> SourceId {
        self.id
    }

    /// Display name supplied when the source was loaded.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Original byte sequence, including a leading BOM and any invalid bytes.
    #[must_use]
    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }

    /// Original byte length.
    #[must_use]
    pub fn len(&self) -> usize {
        self.bytes.len()
    }

    /// Whether the source contains no bytes.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.bytes.is_empty()
    }

    /// First strict UTF-8 error, if any.
    #[must_use]
    pub const fn utf8_issue(&self) -> Option<Utf8Issue> {
        self.utf8_issue
    }

    /// Validated UTF-8 text. No replacement characters are inserted.
    pub fn text(&self) -> Result<&str, Utf8Issue> {
        match std::str::from_utf8(&self.bytes) {
            Ok(text) => Ok(text),
            Err(error) => Err(Utf8Issue {
                valid_up_to: error.valid_up_to(),
                error_len: error.error_len(),
            }),
        }
    }

    /// Checks source identity, byte bounds, and UTF-8 boundaries before slicing.
    pub fn slice(&self, span: Span) -> Result<&str, SourceAccessError> {
        if span.source_id() != self.id {
            return Err(SourceAccessError::WrongSource {
                expected: self.id,
                actual: span.source_id(),
            });
        }
        if span.end() > self.bytes.len() {
            return Err(SourceAccessError::OutOfBounds {
                end: span.end(),
                source_len: self.bytes.len(),
            });
        }
        let text = self.text().map_err(SourceAccessError::InvalidUtf8)?;
        if !text.is_char_boundary(span.start()) {
            return Err(SourceAccessError::NotCharBoundary(span.start()));
        }
        if !text.is_char_boundary(span.end()) {
            return Err(SourceAccessError::NotCharBoundary(span.end()));
        }
        text.get(span.start()..span.end())
            .ok_or(SourceAccessError::OutOfBounds {
                end: span.end(),
                source_len: self.bytes.len(),
            })
    }

    /// Creates a checked span against this source's byte buffer.
    pub fn span(&self, start: usize, end: usize) -> Result<Span, SpanError> {
        Span::new(self.id, start, end, self.bytes.len())
    }

    /// Creates the zero-width span at the source's byte EOF.
    #[must_use]
    pub fn eof_span(&self) -> Span {
        Span::eof(self.id, self.bytes.len())
    }
}

/// Errors from checked source slicing.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SourceAccessError {
    /// The span belongs to another source unit.
    WrongSource {
        expected: SourceId,
        actual: SourceId,
    },
    /// The span endpoint exceeds the source buffer.
    OutOfBounds { end: usize, source_len: usize },
    /// A text operation was attempted on invalid UTF-8.
    InvalidUtf8(Utf8Issue),
    /// An endpoint splits a UTF-8 scalar.
    NotCharBoundary(usize),
}

fn next_source_id() -> Result<SourceId, SourceError> {
    NEXT_SOURCE_ID
        .try_update(Ordering::Relaxed, Ordering::Relaxed, |current| {
            current.checked_add(1)
        })
        .map(SourceId)
        .map_err(|_| SourceError::IdentityExhausted)
}
