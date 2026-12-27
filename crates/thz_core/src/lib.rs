//! Núcleo da linguagem THZ-LANG em Rust puro.
//!
//! Implementa primitivos fundamentais com conformidade normativa:
//! - [`DecimalFixo`]: aritmética decimal exata baseada em `i128` escalado (ISO/IEC 10967),
//!   sem ponto flutuante binário (`f32`/`f64`) e com arredondamento meio-par (*Half-Even*).
//! - [`Token`] e [`tokenize_basic`]: base léxica inicial para paridade com `jvm/thz-core-jvm`.

pub const THZ_VERSION: &str = env!("CARGO_PKG_VERSION");

/// Decimal exato escalado em `i128` (sem IEEE 754 binário).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DecimalFixo {
    unscaled: i128,
    scale: u32,
}

impl DecimalFixo {
    /// Cria um novo `DecimalFixo` a partir do valor inteiro escalado e da escala.
    pub const fn from_unscaled(unscaled: i128, scale: u32) -> Self {
        Self { unscaled, scale }
    }

    pub const fn unscaled(self) -> i128 {
        self.unscaled
    }

    pub const fn scale(self) -> u32 {
        self.scale
    }

    /// Soma dois valores com a mesma escala.
    pub fn checked_add(self, rhs: Self) -> Option<Self> {
        if self.scale != rhs.scale {
            return None;
        }
        Some(Self {
            unscaled: self.unscaled.checked_add(rhs.unscaled)?,
            scale: self.scale,
        })
    }

    /// Subtrai dois valores com a mesma escala.
    pub fn checked_sub(self, rhs: Self) -> Option<Self> {
        if self.scale != rhs.scale {
            return None;
        }
        Some(Self {
            unscaled: self.unscaled.checked_sub(rhs.unscaled)?,
            scale: self.scale,
        })
    }

    /// Reduz a escala aplicando arredondamento bancário meio-par (*Half-Even*).
    pub fn round_half_even(self, target_scale: u32) -> Option<Self> {
        if target_scale >= self.scale {
            let diff = target_scale - self.scale;
            let factor = 10_i128.checked_pow(diff)?;
            return Some(Self {
                unscaled: self.unscaled.checked_mul(factor)?,
                scale: target_scale,
            });
        }
        let diff = self.scale - target_scale;
        let factor = 10_i128.checked_pow(diff)?;
        let q = self.unscaled / factor;
        let r = self.unscaled % factor;
        let abs_r = r.abs();
        let half = factor / 2;

        let adjusted = if abs_r > half || (abs_r == half && q % 2 != 0) {
            if r >= 0 {
                q + 1
            } else {
                q - 1
            }
        } else {
            q
        };

        Some(Self {
            unscaled: adjusted,
            scale: target_scale,
        })
    }
}

/// Categoria básica de token para verificação léxica inicial.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TokenKind {
    Ident,
    Number,
    StringLit,
    Symbol(char),
}

/// Token léxico com posição de linha e coluna (base 1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Token {
    pub kind: TokenKind,
    pub lexeme: String,
    pub line: usize,
    pub col: usize,
}

/// Tokenizador léxico inicial para arquivos `.thz` / `.thzui`.
pub fn tokenize_basic(source: &str) -> Result<Vec<Token>, String> {
    let mut tokens = Vec::new();
    let mut chars = source.char_indices().peekable();
    let mut line = 1usize;
    let mut col = 1usize;

    while let Some((_, ch)) = chars.peek().copied() {
        if ch == '\n' {
            chars.next();
            line += 1;
            col = 1;
            continue;
        }
        if ch.is_whitespace() {
            chars.next();
            col += 1;
            continue;
        }
        if ch == '/' {
            let mut look = chars.clone();
            look.next();
            if matches!(look.peek(), Some((_, '/'))) {
                while let Some((_, c)) = chars.peek().copied() {
                    if c == '\n' {
                        break;
                    }
                    chars.next();
                    col += 1;
                }
                continue;
            }
        }

        let start_line = line;
        let start_col = col;

        if ch.is_alphabetic() || ch == '_' {
            let mut lexeme = String::new();
            while let Some((_, c)) = chars.peek().copied() {
                if c.is_alphanumeric() || c == '_' {
                    lexeme.push(c);
                    chars.next();
                    col += 1;
                } else {
                    break;
                }
            }
            tokens.push(Token {
                kind: TokenKind::Ident,
                lexeme,
                line: start_line,
                col: start_col,
            });
        } else if ch.is_ascii_digit() {
            let mut lexeme = String::new();
            while let Some((_, c)) = chars.peek().copied() {
                if c.is_ascii_digit() || c == '.' {
                    lexeme.push(c);
                    chars.next();
                    col += 1;
                } else {
                    break;
                }
            }
            tokens.push(Token {
                kind: TokenKind::Number,
                lexeme,
                line: start_line,
                col: start_col,
            });
        } else if ch == '"' {
            chars.next();
            col += 1;
            let mut lexeme = String::new();
            let mut closed = false;
            while let Some((_, c)) = chars.next() {
                col += 1;
                if c == '"' {
                    closed = true;
                    break;
                }
                if c == '\n' {
                    line += 1;
                    col = 1;
                }
                lexeme.push(c);
            }
            if !closed {
                return Err(format!(
                    "[Erro Sintático][Linha {start_line}:{start_col}] String não terminada"
                ));
            }
            tokens.push(Token {
                kind: TokenKind::StringLit,
                lexeme,
                line: start_line,
                col: start_col,
            });
        } else {
            chars.next();
            col += 1;
            tokens.push(Token {
                kind: TokenKind::Symbol(ch),
                lexeme: ch.to_string(),
                line: start_line,
                col: start_col,
            });
        }
    }

    Ok(tokens)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decimal_fixo_half_even_rounding() {
        assert_eq!(
            DecimalFixo::from_unscaled(25, 1).round_half_even(0),
            Some(DecimalFixo::from_unscaled(2, 0))
        );
        assert_eq!(
            DecimalFixo::from_unscaled(35, 1).round_half_even(0),
            Some(DecimalFixo::from_unscaled(4, 0))
        );
        assert_eq!(
            DecimalFixo::from_unscaled(-25, 1).round_half_even(0),
            Some(DecimalFixo::from_unscaled(-2, 0))
        );
        assert_eq!(
            DecimalFixo::from_unscaled(-35, 1).round_half_even(0),
            Some(DecimalFixo::from_unscaled(-4, 0))
        );
    }

    #[test]
    fn decimal_fixo_add_requires_same_scale() {
        let a = DecimalFixo::from_unscaled(1050, 2);
        let b = DecimalFixo::from_unscaled(225, 2);
        let c = DecimalFixo::from_unscaled(1, 0);
        assert_eq!(a.checked_add(b), Some(DecimalFixo::from_unscaled(1275, 2)));
        assert_eq!(a.checked_add(c), None);
    }

    #[test]
    fn tokenize_basic_handles_comments_and_positions() {
        let src = "// comentario\nval total = 100.50\n";
        let tokens = tokenize_basic(src).expect("tokenize");
        assert_eq!(tokens.len(), 4);
        assert_eq!(tokens[0].lexeme, "val");
        assert_eq!(tokens[0].line, 2);
        assert_eq!(tokens[3].kind, TokenKind::Number);
        assert_eq!(tokens[3].lexeme, "100.50");
    }

    #[test]
    fn tokenize_basic_reports_unterminated_string() {
        let err = tokenize_basic("print \"abc").unwrap_err();
        assert!(err.contains("[Erro Sintático][Linha 1:7]"));
    }
}
