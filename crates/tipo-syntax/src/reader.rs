#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub struct Span {
    pub start: usize,
    pub end: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Datum {
    pub kind: DatumKind,
    pub span: Span,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DatumKind {
    Symbol(String),
    Int(i64),
    Bool(bool),
    String(String),
    List(Vec<Datum>),
    Vector(Vec<Datum>),
    Quote(Box<Datum>),
    Quasiquote(Box<Datum>),
    Unquote(Box<Datum>),
    UnquoteSplicing(Box<Datum>),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParseError {
    pub message: String,
    pub offset: usize,
}

impl std::fmt::Display for ParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} at byte {}", self.message, self.offset)
    }
}

impl std::error::Error for ParseError {}

struct Parser<'a> {
    input: &'a str,
    pos: usize,
}

impl<'a> Parser<'a> {
    fn new(input: &'a str) -> Self {
        Self { input, pos: 0 }
    }

    fn error(&self, message: impl Into<String>) -> ParseError {
        ParseError {
            message: message.into(),
            offset: self.pos,
        }
    }

    fn peek(&self) -> Option<char> {
        self.input[self.pos..].chars().next()
    }

    fn starts_with(&self, text: &str) -> bool {
        self.input[self.pos..].starts_with(text)
    }

    fn bump(&mut self) -> Option<char> {
        let ch = self.peek()?;
        self.pos += ch.len_utf8();
        Some(ch)
    }

    fn skip_space_and_comments(&mut self) -> Result<(), ParseError> {
        loop {
            while let Some(ch) = self.peek() {
                if ch.is_whitespace() {
                    self.bump();
                } else {
                    break;
                }
            }

            if self.starts_with(";") {
                while let Some(ch) = self.bump() {
                    if ch == '\n' {
                        break;
                    }
                }
                continue;
            }

            if self.starts_with("#|") {
                let start = self.pos;
                self.bump();
                self.bump();
                let mut depth = 1usize;
                while self.peek().is_some() {
                    if self.starts_with("#|") {
                        self.bump();
                        self.bump();
                        depth += 1;
                    } else if self.starts_with("|#") {
                        self.bump();
                        self.bump();
                        depth -= 1;
                        if depth == 0 {
                            break;
                        }
                    } else {
                        self.bump();
                    }
                }
                if depth != 0 {
                    return Err(ParseError {
                        message: "unterminated block comment".into(),
                        offset: start,
                    });
                }
                continue;
            }

            break;
        }
        Ok(())
    }

    fn parse_datum(&mut self) -> Result<Datum, ParseError> {
        self.skip_space_and_comments()?;
        let start = self.pos;
        let Some(ch) = self.peek() else {
            return Err(self.error("expected datum"));
        };

        match ch {
            '\'' => {
                self.bump();
                let inner = self.parse_datum()?;
                Ok(Datum {
                    kind: DatumKind::Quote(Box::new(inner)),
                    span: Span {
                        start,
                        end: self.pos,
                    },
                })
            }
            '`' => {
                self.bump();
                let inner = self.parse_datum()?;
                Ok(Datum {
                    kind: DatumKind::Quasiquote(Box::new(inner)),
                    span: Span {
                        start,
                        end: self.pos,
                    },
                })
            }
            ',' => {
                self.bump();
                let splicing = if self.peek() == Some('@') {
                    self.bump();
                    true
                } else {
                    false
                };
                let inner = self.parse_datum()?;
                let kind = if splicing {
                    DatumKind::UnquoteSplicing(Box::new(inner))
                } else {
                    DatumKind::Unquote(Box::new(inner))
                };
                Ok(Datum {
                    kind,
                    span: Span {
                        start,
                        end: self.pos,
                    },
                })
            }
            '(' => self.parse_list(')'),
            '#' if self.starts_with("#(") => {
                self.bump();
                self.bump();
                self.parse_sequence(DatumKind::Vector, ')')
            }
            ')' => Err(self.error("unexpected ')'")),
            '"' => self.parse_string(),
            _ => self.parse_atom(),
        }
    }

    fn parse_list(&mut self, close: char) -> Result<Datum, ParseError> {
        let start = self.pos;
        self.bump();
        let mut items = Vec::new();
        loop {
            self.skip_space_and_comments()?;
            if self.peek() == Some(close) {
                self.bump();
                break;
            }
            if self.peek().is_none() {
                return Err(ParseError {
                    message: format!("expected '{close}'"),
                    offset: start,
                });
            }
            items.push(self.parse_datum()?);
        }
        Ok(Datum {
            kind: DatumKind::List(items),
            span: Span {
                start,
                end: self.pos,
            },
        })
    }

    fn parse_sequence(
        &mut self,
        make: fn(Vec<Datum>) -> DatumKind,
        close: char,
    ) -> Result<Datum, ParseError> {
        let start = self.pos.saturating_sub(2);
        let mut items = Vec::new();
        loop {
            self.skip_space_and_comments()?;
            if self.peek() == Some(close) {
                self.bump();
                break;
            }
            if self.peek().is_none() {
                return Err(ParseError {
                    message: format!("expected '{close}'"),
                    offset: start,
                });
            }
            items.push(self.parse_datum()?);
        }
        Ok(Datum {
            kind: make(items),
            span: Span {
                start,
                end: self.pos,
            },
        })
    }

    fn parse_string(&mut self) -> Result<Datum, ParseError> {
        let start = self.pos;
        self.bump();
        let mut value = String::new();
        let mut escaped = false;
        while let Some(ch) = self.bump() {
            if escaped {
                value.push(match ch {
                    'n' => '\n',
                    'r' => '\r',
                    't' => '\t',
                    other => other,
                });
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == '"' {
                return Ok(Datum {
                    kind: DatumKind::String(value),
                    span: Span {
                        start,
                        end: self.pos,
                    },
                });
            } else {
                value.push(ch);
            }
        }
        Err(ParseError {
            message: "unterminated string".into(),
            offset: start,
        })
    }

    fn parse_atom(&mut self) -> Result<Datum, ParseError> {
        let start = self.pos;
        while let Some(ch) = self.peek() {
            if ch.is_whitespace() || matches!(ch, '(' | ')' | '\'' | '`' | ',' | ';' | '"') {
                break;
            }
            self.bump();
        }
        let token = &self.input[start..self.pos];
        if token.is_empty() {
            return Err(self.error("invalid atom"));
        }
        let kind = match token {
            "#t" => DatumKind::Bool(true),
            "#f" => DatumKind::Bool(false),
            _ => match token.parse::<i64>() {
                Ok(value) => DatumKind::Int(value),
                Err(_) => DatumKind::Symbol(token.to_string()),
            },
        };
        Ok(Datum {
            kind,
            span: Span {
                start,
                end: self.pos,
            },
        })
    }
}

pub fn parse_all(input: &str) -> Result<Vec<Datum>, ParseError> {
    let mut parser = Parser::new(input);
    let mut datums = Vec::new();
    loop {
        parser.skip_space_and_comments()?;
        if parser.peek().is_none() {
            break;
        }
        datums.push(parser.parse_datum()?);
    }
    Ok(datums)
}
