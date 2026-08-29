//! Bounded syntax inspection for the derived VRML97 corpus.
//!
//! This corpus-private crate recognizes the VRML97 header, lexical values,
//! balanced node/array structure, and declaration markers. It intentionally
//! stops before node-field schemas, defaults, prototype interpretation, or
//! behavior execution. The importer-private [`source`] module adds a bounded
//! identity observation without creating Tokimu scene or asset vocabulary.

pub mod preparation;
pub mod profile;
pub mod source;

use std::{fmt, fs, path::Path};

/// Explicit ceilings applied before or during VRML97 syntax decoding.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Vrml97DecodeLimits {
    pub max_source_bytes: usize,
    pub max_tokens: usize,
    pub max_nesting_depth: usize,
    pub max_identifier_bytes: usize,
    pub max_string_bytes: usize,
    pub max_comment_bytes: usize,
    /// Maximum lexical tokens directly contained by one bracketed array.
    ///
    /// Field-aware element counts belong to later semantic interpretation.
    pub max_array_tokens: usize,
    pub max_declarations: usize,
}

impl Default for Vrml97DecodeLimits {
    fn default() -> Self {
        Self {
            max_source_bytes: 8 * 1024 * 1024,
            max_tokens: 1_000_000,
            max_nesting_depth: 256,
            max_identifier_bytes: 4 * 1024,
            max_string_bytes: 1024 * 1024,
            max_comment_bytes: 1024 * 1024,
            max_array_tokens: 1_000_000,
            max_declarations: 100_000,
        }
    }
}

/// One byte-precise source position. Line and column are one-based.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Vrml97SourceLocation {
    pub byte_offset: usize,
    pub line: usize,
    /// UTF-8 byte column, not a Unicode grapheme column.
    pub column: usize,
}

/// Half-open source span for one retained token.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Vrml97SourceSpan {
    pub start: Vrml97SourceLocation,
    pub end: Vrml97SourceLocation,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Vrml97TokenKind {
    Identifier(String),
    String(String),
    Integer(i64),
    Float(f64),
    True,
    False,
    Null,
    LeftBrace,
    RightBrace,
    LeftBracket,
    RightBracket,
    Comma,
}

impl Vrml97TokenKind {
    fn identifier(&self) -> Option<&str> {
        match self {
            Self::Identifier(value) => Some(value),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Vrml97Token {
    pub kind: Vrml97TokenKind,
    pub span: Vrml97SourceSpan,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Vrml97DeclarationCounts {
    pub definitions: usize,
    pub uses: usize,
    pub routes: usize,
    pub prototypes: usize,
    pub external_prototypes: usize,
}

impl Vrml97DeclarationCounts {
    fn total(self) -> usize {
        self.definitions + self.uses + self.routes + self.prototypes + self.external_prototypes
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Vrml97SyntaxReport {
    pub source_bytes: usize,
    pub token_count: usize,
    pub comment_count: usize,
    pub maximum_nesting_depth: usize,
    pub declarations: Vrml97DeclarationCounts,
}

/// Importer-private syntax evidence. No field or scene semantics are implied.
#[derive(Clone, Debug, PartialEq)]
pub struct Vrml97SyntaxDocument {
    pub tokens: Vec<Vrml97Token>,
    pub report: Vrml97SyntaxReport,
    pub source_fingerprint: String,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Vrml97Delimiter {
    Brace,
    Bracket,
}

impl fmt::Display for Vrml97Delimiter {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Brace => "brace",
            Self::Bracket => "bracket",
        })
    }
}

#[derive(Debug, thiserror::Error)]
pub enum Vrml97Error {
    #[error("failed to read {path}: {source}")]
    Read {
        path: std::path::PathBuf,
        source: std::io::Error,
    },
    #[error("VRML97 input has {actual} bytes, exceeding the limit of {limit}")]
    SourceTooLarge { actual: usize, limit: usize },
    #[error("VRML97 input is not valid UTF-8 at byte {offset}")]
    InvalidUtf8 { offset: usize },
    #[error("missing exact `#VRML V2.0 utf8` header at byte zero")]
    InvalidHeader,
    #[error("VRML97 token count exceeds the configured limit of {limit}")]
    TokenLimit { limit: usize },
    #[error("VRML97 nesting exceeds the configured limit of {limit} at byte {offset}")]
    NestingLimit { offset: usize, limit: usize },
    #[error("VRML97 identifier at byte {offset} exceeds the configured {limit}-byte limit")]
    IdentifierLimit { offset: usize, limit: usize },
    #[error("VRML97 string at byte {offset} exceeds the configured {limit}-byte limit")]
    StringLimit { offset: usize, limit: usize },
    #[error("VRML97 comment at byte {offset} exceeds the configured {limit}-byte limit")]
    CommentLimit { offset: usize, limit: usize },
    #[error("VRML97 array at byte {offset} exceeds the configured {limit}-token limit")]
    ArrayTokenLimit { offset: usize, limit: usize },
    #[error("VRML97 declaration count exceeds the configured limit of {limit}")]
    DeclarationLimit { limit: usize },
    #[error("invalid VRML97 syntax at byte {offset}: {reason}")]
    Syntax { offset: usize, reason: String },
    #[error("unexpected {actual} close at byte {offset}; expected {expected}")]
    MismatchedDelimiter {
        offset: usize,
        actual: Vrml97Delimiter,
        expected: Vrml97Delimiter,
    },
    #[error("unterminated VRML97 {delimiter} opened at byte {offset}")]
    UnterminatedDelimiter {
        offset: usize,
        delimiter: Vrml97Delimiter,
    },
    #[error("unterminated VRML97 string opened at byte {offset}")]
    UnterminatedString { offset: usize },
    #[error("invalid VRML97 escape at byte {offset}: \\{escape}")]
    InvalidEscape { offset: usize, escape: char },
    #[error("invalid VRML97 numeric token `{token}` at byte {offset}")]
    InvalidNumber { offset: usize, token: String },
    #[error("incomplete VRML97 {declaration} declaration at byte {offset}")]
    IncompleteDeclaration {
        offset: usize,
        declaration: &'static str,
    },
}

pub type Vrml97Result<T> = Result<T, Vrml97Error>;

pub fn decode_vrml97_file(
    path: impl AsRef<Path>,
    limits: Vrml97DecodeLimits,
) -> Vrml97Result<Vrml97SyntaxDocument> {
    let path = path.as_ref();
    let bytes = fs::read(path).map_err(|source| Vrml97Error::Read {
        path: path.to_owned(),
        source,
    })?;
    decode_vrml97(&bytes, limits)
}

pub fn decode_vrml97(
    bytes: &[u8],
    limits: Vrml97DecodeLimits,
) -> Vrml97Result<Vrml97SyntaxDocument> {
    if bytes.len() > limits.max_source_bytes {
        return Err(Vrml97Error::SourceTooLarge {
            actual: bytes.len(),
            limit: limits.max_source_bytes,
        });
    }
    let source = std::str::from_utf8(bytes).map_err(|error| Vrml97Error::InvalidUtf8 {
        offset: error.valid_up_to(),
    })?;
    const HEADER: &str = "#VRML V2.0 utf8";
    if !source.starts_with(HEADER)
        || !matches!(
            source.as_bytes().get(HEADER.len()),
            None | Some(b'\r' | b'\n')
        )
    {
        return Err(Vrml97Error::InvalidHeader);
    }

    let mut lexer = Lexer::new(source, limits);
    lexer.skip_header_line();
    let tokens = lexer.lex()?;
    let declarations = validate_declarations(&tokens, limits.max_declarations)?;
    Ok(Vrml97SyntaxDocument {
        report: Vrml97SyntaxReport {
            source_bytes: bytes.len(),
            token_count: tokens.len(),
            comment_count: lexer.comment_count,
            maximum_nesting_depth: lexer.maximum_nesting_depth,
            declarations,
        },
        tokens,
        source_fingerprint: blake3::hash(bytes).to_hex().to_string(),
    })
}

#[derive(Clone, Copy)]
struct DelimiterFrame {
    kind: Vrml97Delimiter,
    opened_at: usize,
    direct_tokens: usize,
}

struct Lexer<'a> {
    source: &'a str,
    bytes: &'a [u8],
    cursor: usize,
    line: usize,
    column: usize,
    limits: Vrml97DecodeLimits,
    delimiters: Vec<DelimiterFrame>,
    maximum_nesting_depth: usize,
    comment_count: usize,
}

impl<'a> Lexer<'a> {
    fn new(source: &'a str, limits: Vrml97DecodeLimits) -> Self {
        Self {
            source,
            bytes: source.as_bytes(),
            cursor: 0,
            line: 1,
            column: 1,
            limits,
            delimiters: Vec::new(),
            maximum_nesting_depth: 0,
            comment_count: 0,
        }
    }

    fn skip_header_line(&mut self) {
        while self.cursor < self.bytes.len() && self.bytes[self.cursor] != b'\n' {
            self.advance_byte();
        }
        if self.cursor < self.bytes.len() {
            self.advance_byte();
        }
    }

    fn lex(&mut self) -> Vrml97Result<Vec<Vrml97Token>> {
        let mut tokens = Vec::new();
        loop {
            self.skip_trivia()?;
            if self.cursor == self.bytes.len() {
                break;
            }
            if tokens.len() >= self.limits.max_tokens {
                return Err(Vrml97Error::TokenLimit {
                    limit: self.limits.max_tokens,
                });
            }
            let start = self.location();
            let kind = match self.bytes[self.cursor] {
                b'{' => {
                    self.count_array_token()?;
                    self.advance_byte();
                    self.open(Vrml97Delimiter::Brace, start.byte_offset)?;
                    Vrml97TokenKind::LeftBrace
                }
                b'}' => {
                    self.advance_byte();
                    self.close(Vrml97Delimiter::Brace, start.byte_offset)?;
                    Vrml97TokenKind::RightBrace
                }
                b'[' => {
                    self.count_array_token()?;
                    self.advance_byte();
                    self.open(Vrml97Delimiter::Bracket, start.byte_offset)?;
                    Vrml97TokenKind::LeftBracket
                }
                b']' => {
                    self.advance_byte();
                    self.close(Vrml97Delimiter::Bracket, start.byte_offset)?;
                    Vrml97TokenKind::RightBracket
                }
                b',' => {
                    self.advance_byte();
                    Vrml97TokenKind::Comma
                }
                b'"' => {
                    self.count_array_token()?;
                    Vrml97TokenKind::String(self.lex_string(start.byte_offset)?)
                }
                _ => {
                    self.count_array_token()?;
                    self.lex_bare(start.byte_offset)?
                }
            };
            tokens.push(Vrml97Token {
                kind,
                span: Vrml97SourceSpan {
                    start,
                    end: self.location(),
                },
            });
        }
        if let Some(frame) = self.delimiters.last() {
            return Err(Vrml97Error::UnterminatedDelimiter {
                offset: frame.opened_at,
                delimiter: frame.kind,
            });
        }
        Ok(tokens)
    }

    fn skip_trivia(&mut self) -> Vrml97Result<()> {
        loop {
            while matches!(self.peek(), Some(b' ' | b'\t' | b'\r' | b'\n' | b'\x0c')) {
                self.advance_byte();
            }
            if self.peek() != Some(b'#') {
                return Ok(());
            }
            self.comment_count += 1;
            let start = self.cursor;
            while self.cursor < self.bytes.len() && self.bytes[self.cursor] != b'\n' {
                self.advance_byte();
                if self.cursor - start > self.limits.max_comment_bytes {
                    return Err(Vrml97Error::CommentLimit {
                        offset: start,
                        limit: self.limits.max_comment_bytes,
                    });
                }
            }
        }
    }

    fn lex_string(&mut self, opened_at: usize) -> Vrml97Result<String> {
        self.advance_byte();
        let mut result = Vec::new();
        while let Some(byte) = self.peek() {
            if byte == b'"' {
                self.advance_byte();
                return String::from_utf8(result).map_err(|error| Vrml97Error::InvalidUtf8 {
                    offset: opened_at + 1 + error.utf8_error().valid_up_to(),
                });
            }
            if byte == b'\\' {
                let escape_offset = self.cursor;
                self.advance_byte();
                let escaped = self
                    .peek()
                    .ok_or(Vrml97Error::UnterminatedString { offset: opened_at })?;
                self.advance_byte();
                result.push(match escaped {
                    b'"' => b'"',
                    b'\\' => b'\\',
                    b'n' => b'\n',
                    b'r' => b'\r',
                    b't' => b'\t',
                    other => {
                        return Err(Vrml97Error::InvalidEscape {
                            offset: escape_offset,
                            escape: char::from(other),
                        });
                    }
                });
            } else {
                result.push(byte);
                self.advance_byte();
            }
            if result.len() > self.limits.max_string_bytes {
                return Err(Vrml97Error::StringLimit {
                    offset: opened_at,
                    limit: self.limits.max_string_bytes,
                });
            }
        }
        Err(Vrml97Error::UnterminatedString { offset: opened_at })
    }

    fn lex_bare(&mut self, start: usize) -> Vrml97Result<Vrml97TokenKind> {
        while let Some(byte) = self.peek() {
            if is_separator(byte) {
                break;
            }
            self.advance_byte();
            if self.cursor - start > self.limits.max_identifier_bytes {
                return Err(Vrml97Error::IdentifierLimit {
                    offset: start,
                    limit: self.limits.max_identifier_bytes,
                });
            }
        }
        if self.cursor == start {
            return Err(Vrml97Error::Syntax {
                offset: start,
                reason: format!("unexpected byte 0x{:02x}", self.bytes[start]),
            });
        }
        let value = &self.source[start..self.cursor];
        match value {
            "TRUE" => Ok(Vrml97TokenKind::True),
            "FALSE" => Ok(Vrml97TokenKind::False),
            "NULL" => Ok(Vrml97TokenKind::Null),
            _ if looks_numeric(value) => parse_number(value, start),
            _ => Ok(Vrml97TokenKind::Identifier(value.to_owned())),
        }
    }

    fn open(&mut self, kind: Vrml97Delimiter, offset: usize) -> Vrml97Result<()> {
        if self.delimiters.len() >= self.limits.max_nesting_depth {
            return Err(Vrml97Error::NestingLimit {
                offset,
                limit: self.limits.max_nesting_depth,
            });
        }
        self.delimiters.push(DelimiterFrame {
            kind,
            opened_at: offset,
            direct_tokens: 0,
        });
        self.maximum_nesting_depth = self.maximum_nesting_depth.max(self.delimiters.len());
        Ok(())
    }

    fn close(&mut self, actual: Vrml97Delimiter, offset: usize) -> Vrml97Result<()> {
        let Some(frame) = self.delimiters.pop() else {
            return Err(Vrml97Error::Syntax {
                offset,
                reason: format!("unexpected closing {actual}"),
            });
        };
        if frame.kind != actual {
            return Err(Vrml97Error::MismatchedDelimiter {
                offset,
                actual,
                expected: frame.kind,
            });
        }
        Ok(())
    }

    fn count_array_token(&mut self) -> Vrml97Result<()> {
        let limit = self.limits.max_array_tokens;
        if let Some(frame) = self.delimiters.last_mut() {
            if frame.kind == Vrml97Delimiter::Bracket {
                frame.direct_tokens += 1;
                if frame.direct_tokens > limit {
                    return Err(Vrml97Error::ArrayTokenLimit {
                        offset: frame.opened_at,
                        limit,
                    });
                }
            }
        }
        Ok(())
    }

    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.cursor).copied()
    }

    fn advance_byte(&mut self) {
        let byte = self.bytes[self.cursor];
        self.cursor += 1;
        if byte == b'\n' {
            self.line += 1;
            self.column = 1;
        } else {
            self.column += 1;
        }
    }

    fn location(&self) -> Vrml97SourceLocation {
        Vrml97SourceLocation {
            byte_offset: self.cursor,
            line: self.line,
            column: self.column,
        }
    }
}

fn is_separator(byte: u8) -> bool {
    matches!(
        byte,
        b' ' | b'\t' | b'\r' | b'\n' | b'\x0c' | b'#' | b'"' | b'{' | b'}' | b'[' | b']' | b','
    )
}

fn looks_numeric(value: &str) -> bool {
    value
        .as_bytes()
        .first()
        .is_some_and(|byte| byte.is_ascii_digit() || matches!(byte, b'+' | b'-' | b'.'))
}

fn parse_number(value: &str, offset: usize) -> Vrml97Result<Vrml97TokenKind> {
    let (negative, unsigned) = value
        .strip_prefix('-')
        .map_or((false, value), |rest| (true, rest));
    let unsigned = unsigned.strip_prefix('+').unwrap_or(unsigned);
    if let Some(hex) = unsigned
        .strip_prefix("0x")
        .or_else(|| unsigned.strip_prefix("0X"))
    {
        let magnitude = i64::from_str_radix(hex, 16).map_err(|_| Vrml97Error::InvalidNumber {
            offset,
            token: value.to_owned(),
        })?;
        return Ok(Vrml97TokenKind::Integer(if negative {
            -magnitude
        } else {
            magnitude
        }));
    }
    if !value.contains(['.', 'e', 'E']) {
        if let Ok(integer) = value.parse::<i64>() {
            return Ok(Vrml97TokenKind::Integer(integer));
        }
    }
    let float = value
        .parse::<f64>()
        .map_err(|_| Vrml97Error::InvalidNumber {
            offset,
            token: value.to_owned(),
        })?;
    if !float.is_finite() {
        return Err(Vrml97Error::InvalidNumber {
            offset,
            token: value.to_owned(),
        });
    }
    Ok(Vrml97TokenKind::Float(float))
}

fn validate_declarations(
    tokens: &[Vrml97Token],
    limit: usize,
) -> Vrml97Result<Vrml97DeclarationCounts> {
    let mut counts = Vrml97DeclarationCounts::default();
    for (index, token) in tokens.iter().enumerate() {
        let Some(identifier) = token.kind.identifier() else {
            continue;
        };
        let required_identifiers = match identifier {
            "DEF" => {
                counts.definitions += 1;
                1
            }
            "USE" => {
                counts.uses += 1;
                1
            }
            "PROTO" => {
                counts.prototypes += 1;
                1
            }
            "EXTERNPROTO" => {
                counts.external_prototypes += 1;
                1
            }
            "ROUTE" => {
                counts.routes += 1;
                3
            }
            _ => continue,
        };
        if counts.total() > limit {
            return Err(Vrml97Error::DeclarationLimit { limit });
        }
        let complete = if identifier == "ROUTE" {
            tokens
                .get(index + 1)
                .and_then(|value| value.kind.identifier())
                .is_some()
                && tokens
                    .get(index + 2)
                    .and_then(|value| value.kind.identifier())
                    == Some("TO")
                && tokens
                    .get(index + 3)
                    .and_then(|value| value.kind.identifier())
                    .is_some()
        } else {
            (1..=required_identifiers).all(|offset| {
                tokens
                    .get(index + offset)
                    .and_then(|value| value.kind.identifier())
                    .is_some()
            })
        };
        if !complete {
            let declaration = match identifier {
                "DEF" => "DEF",
                "USE" => "USE",
                "PROTO" => "PROTO",
                "EXTERNPROTO" => "EXTERNPROTO",
                "ROUTE" => "ROUTE",
                _ => unreachable!(),
            };
            return Err(Vrml97Error::IncompleteDeclaration {
                offset: token.span.start.byte_offset,
                declaration,
            });
        }
    }
    Ok(counts)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn decode(source: &str) -> Vrml97Result<Vrml97SyntaxDocument> {
        decode_vrml97(source.as_bytes(), Vrml97DecodeLimits::default())
    }

    #[test]
    fn decodes_bounded_structure_and_declarations() {
        let source = concat!(
            "#VRML V2.0 utf8\n",
            "# comment\n",
            "PROTO P [ field SFString label \"a\\nvalue\" ] { Group { } }\n",
            "DEF ROOT Group { children [ USE ROOT ] }\n",
            "ROUTE TIMER.fraction_changed TO POSITION.set_fraction\n",
        );
        let document = decode(source).unwrap();
        assert_eq!(document.report.declarations.prototypes, 1);
        assert_eq!(document.report.declarations.definitions, 1);
        assert_eq!(document.report.declarations.uses, 1);
        assert_eq!(document.report.declarations.routes, 1);
        assert_eq!(document.report.maximum_nesting_depth, 2);
        assert_eq!(document.report.comment_count, 1);
        assert_eq!(document.tokens[0].span.start.line, 3);
    }

    #[test]
    fn rejects_non_vrml97_header() {
        assert!(matches!(
            decode("#VRML V1.0 ascii\nGroup { }").unwrap_err(),
            Vrml97Error::InvalidHeader
        ));
    }

    #[test]
    fn rejects_mismatched_and_unterminated_delimiters() {
        assert!(matches!(
            decode("#VRML V2.0 utf8\nGroup { children [ }]").unwrap_err(),
            Vrml97Error::MismatchedDelimiter { .. }
        ));
        assert!(matches!(
            decode("#VRML V2.0 utf8\nGroup {").unwrap_err(),
            Vrml97Error::UnterminatedDelimiter { .. }
        ));
    }

    #[test]
    fn enforces_source_token_depth_string_comment_and_array_limits() {
        let cases = [
            (
                "#VRML V2.0 utf8\nGroup {}",
                Vrml97DecodeLimits {
                    max_source_bytes: 8,
                    ..Vrml97DecodeLimits::default()
                },
                "source",
            ),
            (
                "#VRML V2.0 utf8\nGroup {}",
                Vrml97DecodeLimits {
                    max_tokens: 1,
                    ..Vrml97DecodeLimits::default()
                },
                "token",
            ),
            (
                "#VRML V2.0 utf8\nGroup { children [ Group {} ] }",
                Vrml97DecodeLimits {
                    max_nesting_depth: 2,
                    ..Vrml97DecodeLimits::default()
                },
                "nesting",
            ),
            (
                "#VRML V2.0 utf8\nWorldInfo { title \"long\" }",
                Vrml97DecodeLimits {
                    max_string_bytes: 2,
                    ..Vrml97DecodeLimits::default()
                },
                "string",
            ),
            (
                "#VRML V2.0 utf8\n# long comment\nGroup {}",
                Vrml97DecodeLimits {
                    max_comment_bytes: 3,
                    ..Vrml97DecodeLimits::default()
                },
                "comment",
            ),
            (
                "#VRML V2.0 utf8\nGroup { children [ 1 2 3 ] }",
                Vrml97DecodeLimits {
                    max_array_tokens: 2,
                    ..Vrml97DecodeLimits::default()
                },
                "array",
            ),
        ];
        for (source, limits, label) in cases {
            assert!(
                decode_vrml97(source.as_bytes(), limits).is_err(),
                "{label} limit did not reject"
            );
        }
    }

    #[test]
    fn rejects_invalid_escape_number_and_incomplete_route() {
        assert!(matches!(
            decode("#VRML V2.0 utf8\nWorldInfo { title \"bad\\q\" }").unwrap_err(),
            Vrml97Error::InvalidEscape { .. }
        ));
        assert!(matches!(
            decode("#VRML V2.0 utf8\nShape { value 1e--2 }").unwrap_err(),
            Vrml97Error::InvalidNumber { .. }
        ));
        assert!(matches!(
            decode("#VRML V2.0 utf8\nROUTE SOURCE.value TO").unwrap_err(),
            Vrml97Error::IncompleteDeclaration { .. }
        ));
    }

    #[test]
    fn all_selected_derived_candidates_are_lexically_decodable() {
        let fixture_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../../third-party/fixtures/vrml97-corpus/derived-from-pinned-x3d");
        let paths = collect_vrml_files(&fixture_root);
        assert_eq!(paths.len(), 13);
        for path in paths {
            decode_vrml97_file(&path, Vrml97DecodeLimits::default())
                .unwrap_or_else(|error| panic!("{}: {error}", path.display()));
        }
    }

    #[test]
    fn reduced_diagnostics_reject_or_defer_at_the_attributed_boundary() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../../third-party/fixtures/vrml97-corpus/tokimu-reduced-diagnostics");
        let default_limits = Vrml97DecodeLimits::default();
        let rejecting = [
            ("invalid-header.wrl", "header"),
            ("unterminated-string.wrl", "string"),
            ("mismatched-delimiter.wrl", "delimiter"),
            ("invalid-number.wrl", "number"),
            ("invalid-escape.wrl", "escape"),
        ];
        for (name, label) in rejecting {
            assert!(
                decode_vrml97_file(root.join(name), default_limits).is_err(),
                "{label} diagnostic did not reject"
            );
        }

        let depth_limits = Vrml97DecodeLimits {
            max_nesting_depth: 4,
            ..default_limits
        };
        assert!(matches!(
            decode_vrml97_file(root.join("depth-limit-seed.wrl"), depth_limits).unwrap_err(),
            Vrml97Error::NestingLimit { .. }
        ));
        let array_limits = Vrml97DecodeLimits {
            max_array_tokens: 4,
            ..default_limits
        };
        assert!(matches!(
            decode_vrml97_file(root.join("array-limit-seed.wrl"), array_limits).unwrap_err(),
            Vrml97Error::ArrayTokenLimit { .. }
        ));

        for deferred in [
            "missing-local-resource.wrl",
            "unsupported-script-retained.wrl",
        ] {
            decode_vrml97_file(root.join(deferred), default_limits)
                .unwrap_or_else(|error| panic!("{deferred}: {error}"));
        }
    }

    fn collect_vrml_files(root: &Path) -> Vec<PathBuf> {
        let mut pending = vec![root.to_owned()];
        let mut paths = Vec::new();
        while let Some(directory) = pending.pop() {
            for entry in fs::read_dir(directory).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    pending.push(path);
                } else if path.extension().and_then(|value| value.to_str()) == Some("wrl") {
                    paths.push(path);
                }
            }
        }
        paths.sort();
        paths
    }
}
