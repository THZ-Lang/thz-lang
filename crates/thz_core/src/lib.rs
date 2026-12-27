//! Pure-Rust THZ-Lang core engine (zero JVM required).
//! Aligned with the authoritative THZ-Lang specification (`THZ-Lang-Ref`):
//! Dual-Syntax Lexer, Parser/AST (Foundational + Modern), Static Checker (`check`),
//! Formatter (`fmt_source`), Auditor (`audit`), DocGen (`docgen`), IR emitter (`emit_ir`),
//! and Native Interpreter (`run_native`).

pub mod canonical;
pub mod transpile;
pub mod vm;
pub use canonical::{
    emit_canonical_dsl, emit_canonical_dsl_to_dir, is_modern_thz, modern_to_canonical,
};
pub use transpile::{
    ensure_thz_handler_stub, generate_thz_form_stub, transpile_form_thz, transpile_forms_in,
};

use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic {
    pub line: usize,
    pub col: usize,
    pub severity: &'static str,
    pub message: String,
}

impl std::fmt::Display for Diagnostic {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "[Linha {}:{}] [{}] {}", self.line, self.col, self.severity, self.message)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum TokenKind {
    Ident(String),
    Str(String),
    Number(f64),
    LBrace,
    RBrace,
    LParen,
    RParen,
    LBracket,
    RBracket,
    Colon,
    ColonEq,
    Comma,
    Dot,
    Semi,
    Arrow,
    FatArrow,
    LArrow,
    Plus,
    Minus,
    Star,
    Slash,
    Eq,
    EqEq,
    BangEq,
    Bang,
    Lt,
    Le,
    Gt,
    Ge,
    AndAnd,
    OrOr,
    Newline,
    Eof,
}

#[derive(Debug, Clone)]
pub struct Token {
    pub kind: TokenKind,
    pub line: usize,
    pub col: usize,
}

pub fn tokenize(src: &str) -> Result<Vec<Token>, Diagnostic> {
    let mut tokens = Vec::new();
    let chars: Vec<char> = src.chars().collect();
    let mut i = 0usize;
    let mut line = 1usize;
    let mut col = 1usize;

    while i < chars.len() {
        let ch = chars[i];
        let next = chars.get(i + 1).copied();
        match ch {
            ' ' | '\t' | '\r' => {
                i += 1;
                col += 1;
            }
            '\n' => {
                tokens.push(Token { kind: TokenKind::Newline, line, col });
                i += 1;
                line += 1;
                col = 1;
            }
            '#' => {
                while i < chars.len() && chars[i] != '\n' {
                    i += 1;
                    col += 1;
                }
            }
            '/' if next == Some('/') => {
                while i < chars.len() && chars[i] != '\n' {
                    i += 1;
                    col += 1;
                }
            }
            '/' if next == Some('*') => {
                let start_line = line;
                let start_col = col;
                i += 2;
                col += 2;
                let mut closed = false;
                while i + 1 < chars.len() {
                    if chars[i] == '*' && chars[i + 1] == '/' {
                        i += 2;
                        col += 2;
                        closed = true;
                        break;
                    }
                    if chars[i] == '\n' {
                        line += 1;
                        col = 1;
                    } else {
                        col += 1;
                    }
                    i += 1;
                }
                if !closed {
                    return Err(Diagnostic {
                        line: start_line,
                        col: start_col,
                        severity: "ERROR",
                        message: "Unterminated /* ... */ comment".into(),
                    });
                }
            }
            '{' => { tokens.push(Token { kind: TokenKind::LBrace, line, col }); i += 1; col += 1; }
            '}' => { tokens.push(Token { kind: TokenKind::RBrace, line, col }); i += 1; col += 1; }
            '(' => { tokens.push(Token { kind: TokenKind::LParen, line, col }); i += 1; col += 1; }
            ')' => { tokens.push(Token { kind: TokenKind::RParen, line, col }); i += 1; col += 1; }
            '[' => { tokens.push(Token { kind: TokenKind::LBracket, line, col }); i += 1; col += 1; }
            ']' => { tokens.push(Token { kind: TokenKind::RBracket, line, col }); i += 1; col += 1; }
            ',' => { tokens.push(Token { kind: TokenKind::Comma, line, col }); i += 1; col += 1; }
            '.' => { tokens.push(Token { kind: TokenKind::Dot, line, col }); i += 1; col += 1; }
            ';' => { tokens.push(Token { kind: TokenKind::Semi, line, col }); i += 1; col += 1; }
            '+' => { tokens.push(Token { kind: TokenKind::Plus, line, col }); i += 1; col += 1; }
            '*' => { tokens.push(Token { kind: TokenKind::Star, line, col }); i += 1; col += 1; }
            '/' => { tokens.push(Token { kind: TokenKind::Slash, line, col }); i += 1; col += 1; }
            ':' => {
                if next == Some('=') {
                    tokens.push(Token { kind: TokenKind::ColonEq, line, col });
                    i += 2; col += 2;
                } else {
                    tokens.push(Token { kind: TokenKind::Colon, line, col });
                    i += 1; col += 1;
                }
            }
            '-' => {
                if next == Some('>') {
                    tokens.push(Token { kind: TokenKind::Arrow, line, col });
                    i += 2; col += 2;
                } else {
                    tokens.push(Token { kind: TokenKind::Minus, line, col });
                    i += 1; col += 1;
                }
            }
            '=' => {
                if next == Some('=') {
                    tokens.push(Token { kind: TokenKind::EqEq, line, col });
                    i += 2; col += 2;
                } else if next == Some('>') {
                    tokens.push(Token { kind: TokenKind::FatArrow, line, col });
                    i += 2; col += 2;
                } else {
                    tokens.push(Token { kind: TokenKind::Eq, line, col });
                    i += 1; col += 1;
                }
            }
            '!' => {
                if next == Some('=') {
                    tokens.push(Token { kind: TokenKind::BangEq, line, col });
                    i += 2; col += 2;
                } else {
                    tokens.push(Token { kind: TokenKind::Bang, line, col });
                    i += 1; col += 1;
                }
            }
            '<' => {
                if next == Some('-') {
                    tokens.push(Token { kind: TokenKind::LArrow, line, col });
                    i += 2; col += 2;
                } else if next == Some('=') {
                    tokens.push(Token { kind: TokenKind::Le, line, col });
                    i += 2; col += 2;
                } else {
                    tokens.push(Token { kind: TokenKind::Lt, line, col });
                    i += 1; col += 1;
                }
            }
            '>' => {
                if next == Some('=') {
                    tokens.push(Token { kind: TokenKind::Ge, line, col });
                    i += 2; col += 2;
                } else {
                    tokens.push(Token { kind: TokenKind::Gt, line, col });
                    i += 1; col += 1;
                }
            }
            '&' if next == Some('&') => {
                tokens.push(Token { kind: TokenKind::AndAnd, line, col });
                i += 2; col += 2;
            }
            '|' if next == Some('|') => {
                tokens.push(Token { kind: TokenKind::OrOr, line, col });
                i += 2; col += 2;
            }
            '"' | '\'' => {
                let quote = ch;
                let start_line = line;
                let start_col = col;
                i += 1; col += 1;
                let mut s = String::new();
                let mut closed = false;
                while i < chars.len() {
                    let c = chars[i];
                    if c == '\\' && i + 1 < chars.len() {
                        s.push(match chars[i + 1] {
                            'n' => '\n',
                            't' => '\t',
                            'r' => '\r',
                            other => other,
                        });
                        i += 2; col += 2;
                        continue;
                    }
                    if c == quote {
                        i += 1; col += 1;
                        closed = true;
                        break;
                    }
                    if c == '\n' { line += 1; col = 1; } else { col += 1; }
                    s.push(c);
                    i += 1;
                }
                if !closed {
                    return Err(Diagnostic {
                        line: start_line,
                        col: start_col,
                        severity: "ERROR",
                        message: "Unterminated string literal".into(),
                    });
                }
                tokens.push(Token { kind: TokenKind::Str(s), line: start_line, col: start_col });
            }
            c if c.is_ascii_digit() => {
                let start_col = col;
                let mut s = String::new();
                while i < chars.len() && (chars[i].is_ascii_digit() || chars[i] == '.' || chars[i] == '_') {
                    if chars[i] != '_' {
                        s.push(chars[i]);
                    }
                    i += 1; col += 1;
                }
                let n = s.parse::<f64>().unwrap_or(0.0);
                tokens.push(Token { kind: TokenKind::Number(n), line, col: start_col });
            }
            c if c.is_alphabetic() || c == '_' => {
                let start_col = col;
                let mut s = String::new();
                while i < chars.len() && (chars[i].is_alphanumeric() || chars[i] == '_') {
                    s.push(chars[i]);
                    i += 1; col += 1;
                }
                tokens.push(Token { kind: TokenKind::Ident(s), line, col: start_col });
            }
            _ => {
                // Skip unknown punctuation gracefully rather than breaking valid scripts/Unicode symbols
                i += 1; col += 1;
            }
        }
    }
    tokens.push(Token { kind: TokenKind::Eof, line, col });
    Ok(tokens)
}

#[derive(Debug, Clone)]
pub struct ThzStruct {
    pub name: String,
    pub layout: Option<String>,
    pub fields: Vec<(String, String)>,
    pub invariants: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct ThzEnum {
    pub name: String,
    pub variants: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct ThzFunction {
    pub name: String,
    pub params: Vec<(String, String)>,
    pub return_type: Option<String>,
    pub body: Vec<String>,
}

#[derive(Debug, Clone, Default)]
pub struct ThzRule {
    pub name: String,
    pub id_regra: Option<String>,
    pub rastreio: Option<String>,
    pub descricao: Option<String>,
    pub exige_count: usize,
    pub garante_count: usize,
    pub operations: Vec<ThzFunction>,
}

#[derive(Debug, Clone, Default)]
pub struct ThzModule {
    pub archetype: String,
    pub name: String,
    pub metadata: Vec<(String, String)>,
    pub structs: Vec<ThzStruct>,
    pub enums: Vec<ThzEnum>,
    pub rules: Vec<ThzRule>,
    pub functions: Vec<ThzFunction>,
    pub top_level_stmts: Vec<String>,
}

fn strip_inline_comment(line: &str) -> &str {
    let mut in_dq = false;
    let mut in_sq = false;
    let bytes = line.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        let b = bytes[i];
        if b == b'\\' {
            i += 2;
            continue;
        }
        if b == b'"' && !in_sq {
            in_dq = !in_dq;
        } else if b == b'\'' && !in_dq {
            in_sq = !in_sq;
        } else if !in_dq && !in_sq {
            if b == b'#' || (b == b'/' && i + 1 < bytes.len() && bytes[i + 1] == b'/') {
                return line[..i].trim();
            }
        }
        i += 1;
    }
    line.trim()
}

fn unquote_str(s: &str) -> String {
    let t = s.trim();
    if t.len() >= 2 && ((t.starts_with('"') && t.ends_with('"')) || (t.starts_with('\'') && t.ends_with('\''))) {
        t[1..t.len() - 1].to_string()
    } else {
        t.to_string()
    }
}

fn parse_sig_params_ret(after_name: &str) -> (Vec<(String, String)>, Option<String>) {
    let mut params = Vec::new();
    let mut ret_ty = None;
    if let Some(open) = after_name.find('(') {
        if let Some(close_rel) = after_name[open + 1..].find(')') {
            let close = open + 1 + close_rel;
            let raw_params = after_name[open + 1..close].trim();
            if !raw_params.is_empty() {
                for part in raw_params.split(',') {
                    let p = part.trim();
                    if let Some((pn, pt)) = p.split_once(':') {
                        params.push((pn.trim().to_string(), pt.trim().to_string()));
                    } else if !p.is_empty() {
                        params.push((p.to_string(), "TEXTO".into()));
                    }
                }
            }
            let tail = after_name[close + 1..].trim();
            let tail_clean = tail.trim_end_matches('{').trim_end_matches(':').trim();
            if let Some(rt) = tail_clean.strip_prefix("->").or_else(|| tail_clean.strip_prefix(':')) {
                let rt = rt.trim();
                if !rt.is_empty() {
                    ret_ty = Some(rt.to_string());
                }
            }
        }
    }
    (params, ret_ty)
}

fn collect_block_body(lines: &[&str], start_idx: usize, is_brace: bool, end_kw: Option<&str>) -> (Vec<String>, usize) {
    let mut body = Vec::new();
    let mut i = start_idx;
    if is_brace {
        let mut depth = 1i32;
        while i < lines.len() && depth > 0 {
            let raw = lines[i];
            let t = strip_inline_comment(raw);
            let opens = t.chars().filter(|&c| c == '{').count() as i32;
            let closes = t.chars().filter(|&c| c == '}').count() as i32;
            depth += opens - closes;
            if depth <= 0 {
                i += 1;
                break;
            }
            if !t.is_empty() {
                body.push(t.to_string());
            }
            i += 1;
        }
        return (body, i);
    }

    // Foundational INICIO ... FIM / FIM_FUNCAO
    while i < lines.len() {
        let t = strip_inline_comment(lines[i]);
        if t.eq_ignore_ascii_case("INICIO") {
            i += 1;
            break;
        }
        if t == "FIM" || end_kw.map(|ek| t == ek).unwrap_or(false) {
            return (body, i + 1);
        }
        // Single-line expression `FUNCAO f(): T = expr`
        if !t.is_empty() && !t.starts_with("EXIGE") && !t.starts_with("GARANTE") {
            break;
        }
        i += 1;
    }

    while i < lines.len() {
        let t = strip_inline_comment(lines[i]);
        if t == "FIM" || end_kw.map(|ek| t == ek).unwrap_or(false) {
            i += 1;
            break;
        }
        if !t.is_empty() {
            body.push(t.to_string());
        }
        i += 1;
    }
    (body, i)
}

/// Parses authentic THZ-Lang declarations (both Foundational PT-BR and Modern `{}` / top-level syntax).
pub fn parse_module(src: &str) -> Result<ThzModule, Diagnostic> {
    let toks = tokenize(src)?;

    // Balance check for braces, parens, brackets
    let mut brace_depth = 0i32;
    let mut paren_depth = 0i32;
    let mut bracket_depth = 0i32;
    for t in &toks {
        match t.kind {
            TokenKind::LBrace => brace_depth += 1,
            TokenKind::RBrace => {
                brace_depth -= 1;
                if brace_depth < 0 {
                    return Err(Diagnostic { line: t.line, col: t.col, severity: "ERROR", message: "Unmatched '}'".into() });
                }
            }
            TokenKind::LParen => paren_depth += 1,
            TokenKind::RParen => {
                paren_depth -= 1;
                if paren_depth < 0 {
                    return Err(Diagnostic { line: t.line, col: t.col, severity: "ERROR", message: "Unmatched ')'".into() });
                }
            }
            TokenKind::LBracket => bracket_depth += 1,
            TokenKind::RBracket => {
                bracket_depth -= 1;
                if bracket_depth < 0 {
                    return Err(Diagnostic { line: t.line, col: t.col, severity: "ERROR", message: "Unmatched ']'".into() });
                }
            }
            _ => {}
        }
    }
    if brace_depth != 0 {
        return Err(Diagnostic { line: 1, col: 1, severity: "ERROR", message: "Unclosed '{' block".into() });
    }
    if paren_depth != 0 {
        return Err(Diagnostic { line: 1, col: 1, severity: "ERROR", message: "Unclosed '('".into() });
    }
    if bracket_depth != 0 {
        return Err(Diagnostic { line: 1, col: 1, severity: "ERROR", message: "Unclosed '['".into() });
    }

    let mut m = ThzModule::default();
    let lines: Vec<&str> = src.lines().collect();
    let mut i = 0usize;
    let mut current_rule: Option<ThzRule> = None;
    let mut rule_brace_depth = 0i32;

    while i < lines.len() {
        let t = strip_inline_comment(lines[i]);
        if t.is_empty() {
            i += 1;
            continue;
        }

        // Track closing of modern brace-style REGRA_NEGOCIO / regra
        if let Some(ref mut _rule) = current_rule {
            if rule_brace_depth > 0 {
                let opens = t.chars().filter(|&c| c == '{').count() as i32;
                let closes = t.chars().filter(|&c| c == '}').count() as i32;
                if t == "}" && rule_brace_depth == 1 {
                    m.rules.push(current_rule.take().unwrap());
                    rule_brace_depth = 0;
                    i += 1;
                    continue;
                }
                rule_brace_depth += opens - closes;
            } else if t == "FIM_REGRA_NEGOCIO" {
                m.rules.push(current_rule.take().unwrap());
                i += 1;
                continue;
            }
        }

        // 1. Module Header: PROGRAMA / TELA / BIBLIOTECA / FERRAMENTA / TESTE / PIPELINE_DADOS / EXTENSAO
        let header_prefixes = [
            "PROGRAMA NEGOCIO ", "PROGRAMA VISUAL ", "PROGRAMA ARQUITETURA ", "PROGRAMA ",
            "programa negocio ", "programa visual ", "programa arquitetura ", "programa ",
            "TELA ", "tela ", "BIBLIOTECA ", "biblioteca ", "FERRAMENTA ", "ferramenta ",
            "TESTE ", "teste ", "PIPELINE_DADOS ", "pipeline_dados ", "EXTENSAO ", "extensao ",
            "MODULO ", "mod ",
        ];
        if m.name.is_empty() {
            if let Some(pfx) = header_prefixes.iter().find(|p| t.starts_with(*p)) {
                m.archetype = pfx.trim().to_uppercase();
                let rest = t[pfx.len()..].trim();
                let mod_name = rest
                    .split(|c: char| c.is_whitespace() || c == '{' || c == ':' || c == '"')
                    .next()
                    .unwrap_or("")
                    .trim();
                m.name = mod_name.to_string();
                i += 1;
                continue;
            }
        }

        // 2. Metadata block: METADADOS_ARQUITETURA ... FIM_METADADOS or metadados { ... }
        if t == "METADADOS_ARQUITETURA" || t.starts_with("metadados") && t.contains('{') {
            let is_brace = t.contains('{');
            i += 1;
            while i < lines.len() {
                let mt = strip_inline_comment(lines[i]);
                if (is_brace && mt == "}") || (!is_brace && mt == "FIM_METADADOS") {
                    i += 1;
                    break;
                }
                if let Some((k, v)) = mt.split_once(':') {
                    m.metadata.push((k.trim().to_string(), unquote_str(v)));
                }
                i += 1;
            }
            continue;
        }

        // 3. Struct / Record: ESTRUTURA / struct / record
        if let Some(rest) = t
            .strip_prefix("ESTRUTURA ")
            .or_else(|| t.strip_prefix("estrutura "))
            .or_else(|| t.strip_prefix("struct "))
            .or_else(|| t.strip_prefix("ENTIDADE "))
        {
            let is_brace = t.contains('{');
            let clean = rest.trim_end_matches('{').trim_end_matches(':').trim();
            let mut parts = clean.split_whitespace();
            let sname = parts.next().unwrap_or("Estrutura").to_string();
            let layout = parts.next().map(|s| s.to_string());
            let mut st = ThzStruct { name: sname, layout, fields: Vec::new(), invariants: Vec::new() };
            i += 1;
            while i < lines.len() {
                let ft = strip_inline_comment(lines[i]);
                if (is_brace && ft == "}") || (!is_brace && ft == "FIM_ESTRUTURA") {
                    i += 1;
                    break;
                }
                if let Some(inv) = ft.strip_prefix("INVARIANTE ").or_else(|| ft.strip_prefix("invariante ")) {
                    st.invariants.push(inv.trim().to_string());
                } else if let Some((fn_name, fn_ty)) = ft.split_once(':') {
                    st.fields.push((
                        fn_name.trim().to_string(),
                        fn_ty.trim().trim_end_matches(',').to_string(),
                    ));
                }
                i += 1;
            }
            m.structs.push(st);
            continue;
        }
        if let Some(rest) = t.strip_prefix("record ") {
            if let Some(open) = rest.find('(') {
                let sname = rest[..open].trim().to_string();
                let (fields, _) = parse_sig_params_ret(&rest[open..]);
                m.structs.push(ThzStruct { name: sname, layout: None, fields, invariants: Vec::new() });
                i += 1;
                continue;
            }
        }

        // 4. Enum: ENUMERACAO / enum
        if let Some(rest) = t
            .strip_prefix("ENUMERACAO ")
            .or_else(|| t.strip_prefix("enumeracao "))
            .or_else(|| t.strip_prefix("enum "))
        {
            let is_brace = t.contains('{');
            let ename = rest.trim_end_matches('{').trim().to_string();
            let mut en = ThzEnum { name: ename, variants: Vec::new() };
            i += 1;
            while i < lines.len() {
                let vt = strip_inline_comment(lines[i]);
                if (is_brace && vt == "}") || (!is_brace && vt == "FIM_ENUMERACAO") {
                    i += 1;
                    break;
                }
                for item in vt.split(',') {
                    let clean = item.trim();
                    if !clean.is_empty() {
                        en.variants.push(clean.to_string());
                    }
                }
                i += 1;
            }
            m.enums.push(en);
            continue;
        }

        // 5. Business Rule: REGRA_NEGOCIO / regra
        if let Some(rest) = t
            .strip_prefix("REGRA_NEGOCIO ")
            .or_else(|| t.strip_prefix("regra "))
            .or_else(|| t.strip_prefix("rule "))
        {
            let is_brace = t.contains('{');
            let rname = rest.trim_end_matches('{').trim_end_matches(':').trim().to_string();
            current_rule = Some(ThzRule { name: rname, ..Default::default() });
            rule_brace_depth = if is_brace { 1 } else { 0 };
            i += 1;
            continue;
        }

        // Inside a REGRA_NEGOCIO: governance metadata & contracts
        if let Some(ref mut rule) = current_rule {
            if let Some(v) = t.strip_prefix("IDENTIFICADOR_REGRA:") {
                rule.id_regra = Some(unquote_str(v));
                i += 1; continue;
            }
            if let Some(v) = t.strip_prefix("RASTREIO_REQUISITO:") {
                rule.rastreio = Some(unquote_str(v));
                i += 1; continue;
            }
            if let Some(v) = t.strip_prefix("DESCRICAO:") {
                rule.descricao = Some(unquote_str(v));
                i += 1; continue;
            }
            if t.starts_with("EXIGE") || t.starts_with("exige ") || t.starts_with("require ") {
                rule.exige_count += 1;
                i += 1; continue;
            }
            if t.starts_with("GARANTE") || t.starts_with("garante ") || t.starts_with("ensure ") {
                rule.garante_count += 1;
                i += 1; continue;
            }
            if t == "CONTRATO_ENTRADA" || t == "FIM_CONTRATO_ENTRADA" || t == "CONTRATO_SAIDA" || t == "FIM_CONTRATO_SAIDA" {
                i += 1; continue;
            }
        }

        // 6. Operations, Procedures, Functions: OPERACAO / PROCEDIMENTO / FUNCAO / fn / operacao / procedimento / funcao
        if let Some((kw, rest)) = [
            "OPERACAO ", "operacao ", "PROCEDIMENTO ", "procedimento ",
            "FUNCAO ", "funcao ", "fn ", "proc ", "func ",
        ]
        .iter()
        .find_map(|p| t.strip_prefix(*p).map(|r| (*p, r)))
        {
            let name_end = rest.find('(').unwrap_or(rest.len());
            let fname = rest[..name_end].trim().to_string();
            let (params, return_type) = parse_sig_params_ret(&rest[name_end..]);
            let is_brace = t.contains('{');
            let end_kw = if kw.trim().eq_ignore_ascii_case("FUNCAO") { Some("FIM_FUNCAO") } else { None };
            let (body, next_i) = collect_block_body(&lines, i + 1, is_brace, end_kw);
            let func = ThzFunction { name: fname, params, return_type, body };
            if let Some(ref mut rule) = current_rule {
                rule.operations.push(func);
            } else {
                m.functions.push(func);
            }
            i = next_i;
            continue;
        }

        // Ignore module terminators in AST
        if matches!(
            t,
            "FIM_PROGRAMA" | "FIM_TELA" | "FIM_BIBLIOTECA" | "FIM_FERRAMENTA"
                | "FIM_TESTE" | "FIM_PIPELINE" | "FIM_EXTENSAO" | "}"
        ) {
            i += 1;
            continue;
        }

        // Top-level statements (Modern .NET 10 / script mode)
        m.top_level_stmts.push(t.to_string());
        i += 1;
    }

    if let Some(rule) = current_rule.take() {
        m.rules.push(rule);
    }

    Ok(m)
}

pub fn check(src: &str) -> Vec<Diagnostic> {
    let mut diags = match parse_module(src) {
        Ok(_) => Vec::new(),
        Err(d) => return vec![d],
    };

    // Check Foundational block terminator pairs when not using brace style
    let mut has_prog = false;
    let mut has_fim_prog = false;
    let mut has_tela = false;
    let mut has_fim_tela = false;
    let mut meta_open = 0i32;
    let mut struct_open = 0i32;
    let mut rule_open = 0i32;

    for (idx, raw) in src.lines().enumerate() {
        let t = strip_inline_comment(raw);
        let ln = idx + 1;
        if (t.starts_with("PROGRAMA ") || t == "PROGRAMA") && !t.contains('{') {
            has_prog = true;
        } else if t == "FIM_PROGRAMA" {
            has_fim_prog = true;
        } else if t.starts_with("TELA ") && !t.contains('{') {
            has_tela = true;
        } else if t == "FIM_TELA" {
            has_fim_tela = true;
        } else if t == "METADADOS_ARQUITETURA" {
            meta_open += 1;
        } else if t == "FIM_METADADOS" {
            meta_open -= 1;
            if meta_open < 0 {
                diags.push(Diagnostic { line: ln, col: 1, severity: "ERROR", message: "FIM_METADADOS sem METADADOS_ARQUITETURA correspondente".into() });
            }
        } else if t.starts_with("ESTRUTURA ") && !t.contains('{') {
            struct_open += 1;
        } else if t == "FIM_ESTRUTURA" {
            struct_open -= 1;
            if struct_open < 0 {
                diags.push(Diagnostic { line: ln, col: 1, severity: "ERROR", message: "FIM_ESTRUTURA sem ESTRUTURA correspondente".into() });
            }
        } else if t.starts_with("REGRA_NEGOCIO ") && !t.contains('{') {
            rule_open += 1;
        } else if t == "FIM_REGRA_NEGOCIO" {
            rule_open -= 1;
            if rule_open < 0 {
                diags.push(Diagnostic { line: ln, col: 1, severity: "ERROR", message: "FIM_REGRA_NEGOCIO sem REGRA_NEGOCIO correspondente".into() });
            }
        }
    }

    if has_prog && !has_fim_prog {
        diags.push(Diagnostic { line: 1, col: 1, severity: "WARN", message: "Bloco PROGRAMA sem terminador FIM_PROGRAMA".into() });
    }
    if has_tela && !has_fim_tela {
        diags.push(Diagnostic { line: 1, col: 1, severity: "WARN", message: "Bloco TELA sem terminador FIM_TELA".into() });
    }
    if meta_open > 0 {
        diags.push(Diagnostic { line: 1, col: 1, severity: "ERROR", message: "METADADOS_ARQUITETURA sem FIM_METADADOS".into() });
    }
    if struct_open > 0 {
        diags.push(Diagnostic { line: 1, col: 1, severity: "ERROR", message: "ESTRUTURA sem FIM_ESTRUTURA".into() });
    }
    if rule_open > 0 {
        diags.push(Diagnostic { line: 1, col: 1, severity: "ERROR", message: "REGRA_NEGOCIO sem FIM_REGRA_NEGOCIO".into() });
    }

    diags
}

pub fn audit(src: &str) -> Vec<String> {
    let diags = check(src);
    let Ok(m) = parse_module(src) else {
        return diags.into_iter().map(|d| d.to_string()).collect();
    };
    let arch = if m.archetype.is_empty() { "SCRIPT" } else { &m.archetype };
    let name = if m.name.is_empty() { "<top-level>" } else { &m.name };
    let total_ops: usize = m.functions.len() + m.rules.iter().map(|r| r.operations.len()).sum::<usize>();
    let total_contracts: usize = m.rules.iter().map(|r| r.exige_count + r.garante_count).sum();

    let mut report = vec![
        format!("Audit OK — {arch} `{name}`"),
        format!(
            "  Metadados: {} | Estruturas: {} | Enums: {} | Regras: {} | Contratos (EXIGE/GARANTE): {} | Ops/Procs: {}",
            m.metadata.len(),
            m.structs.len(),
            m.enums.len(),
            m.rules.len(),
            total_contracts,
            total_ops
        ),
    ];

    for (k, v) in &m.metadata {
        if matches!(k.as_str(), "DOMINIO" | "CAMADA" | "CONFORMIDADE" | "SLO_LATENCIA_MAXIMA") {
            report.push(format!("  [GOV] {k}: {v}"));
        }
    }

    for st in &m.structs {
        if st.fields.iter().any(|(_, t)| t == "f64" || t == "float") {
            report.push(format!(
                "  [WARN] Estrutura `{}` usa ponto flutuante; prefira DECIMAL(P, S) ou MONETARIO(BRL) (ISO/IEC 10967).",
                st.name
            ));
        }
    }

    for rule in &m.rules {
        if rule.rastreio.is_none() {
            report.push(format!("  [INFO] REGRA_NEGOCIO `{}` sem RASTREIO_REQUISITO explícito.", rule.name));
        }
        if rule.exige_count == 0 && rule.garante_count == 0 {
            report.push(format!("  [INFO] REGRA_NEGOCIO `{}` sem contratos EXIGE/GARANTE.", rule.name));
        }
    }

    for d in diags {
        report.push(format!("  {d}"));
    }
    report
}

pub fn fmt_source(src: &str) -> String {
    let mut out = String::new();
    let mut indent = 0usize;

    for raw in src.lines() {
        let line = raw.trim();
        let upper = line.to_ascii_uppercase();

        let is_dedent_before = line.starts_with('}')
            || matches!(
                upper.as_str(),
                "FIM_METADADOS"
                    | "FIM_ESTRUTURA"
                    | "FIM_ENUMERACAO"
                    | "FIM_REGRA_NEGOCIO"
                    | "FIM_CONTRATO_ENTRADA"
                    | "FIM_CONTRATO_SAIDA"
                    | "FIM"
                    | "FIM_FUNCAO"
                    | "FIM_SE"
                    | "SENAO"
                    | "FIM_PARA"
                    | "FIM_ENQUANTO"
                    | "FIM_PROGRAMA"
                    | "FIM_TELA"
                    | "FIM_BIBLIOTECA"
                    | "FIM_FERRAMENTA"
                    | "FIM_TESTE"
                    | "INICIO"
            );

        if is_dedent_before {
            indent = indent.saturating_sub(1);
        }

        if !line.is_empty() {
            for _ in 0..indent {
                out.push_str("    ");
            }
            out.push_str(line);
        }
        out.push('\n');

        let is_indent_after = line.ends_with('{')
            || upper == "METADADOS_ARQUITETURA"
            || upper.starts_with("ESTRUTURA ")
            || upper.starts_with("ENUMERACAO ")
            || upper.starts_with("REGRA_NEGOCIO ")
            || upper == "CONTRATO_ENTRADA"
            || upper == "CONTRATO_SAIDA"
            || upper == "INICIO"
            || (upper.starts_with("SE ") && upper.ends_with(" ENTAO"))
            || upper == "SENAO"
            || (upper.starts_with("PARA ") && upper.ends_with(" FACA"))
            || (upper.starts_with("ENQUANTO ") && upper.ends_with(" FACA"));

        if is_indent_after {
            indent += 1;
        }
    }
    out
}

pub fn docgen(src: &str) -> String {
    let Ok(m) = parse_module(src) else {
        return "Erro: corrija os problemas de sintaxe antes de gerar a documentação.".into();
    };
    let arch = if m.archetype.is_empty() { "SCRIPT" } else { &m.archetype };
    let name = if m.name.is_empty() { "top-level" } else { &m.name };
    let mut out = format!("# {arch} `{name}`\n\n");

    if !m.metadata.is_empty() {
        out.push_str("## Metadados Arquiteturais\n| Chave | Valor |\n| --- | --- |\n");
        for (k, v) in &m.metadata {
            out.push_str(&format!("| `{k}` | {v} |\n"));
        }
        out.push('\n');
    }

    if !m.structs.is_empty() {
        out.push_str("## Estruturas\n");
        for st in &m.structs {
            let fs = st.fields.iter().map(|(n, t)| format!("{n}: {t}")).collect::<Vec<_>>().join(", ");
            out.push_str(&format!("- **{}** ({fs})\n", st.name));
        }
        out.push('\n');
    }

    if !m.enums.is_empty() {
        out.push_str("## Enumerações\n");
        for en in &m.enums {
            out.push_str(&format!("- **{}**: {}\n", en.name, en.variants.join(", ")));
        }
        out.push('\n');
    }

    if !m.rules.is_empty() {
        out.push_str("## Regras de Negócio\n");
        for r in &m.rules {
            out.push_str(&format!(
                "- **{}** (EXIGE: {}, GARANTE: {})\n",
                r.name, r.exige_count, r.garante_count
            ));
            for op in &r.operations {
                let ps = op.params.iter().map(|(n, t)| format!("{n}: {t}")).collect::<Vec<_>>().join(", ");
                let rt = op.return_type.as_deref().map(|t| format!(": {t}")).unwrap_or_default();
                out.push_str(&format!("  - `OPERACAO {}({ps}){rt}`\n", op.name));
            }
        }
        out.push('\n');
    }

    if !m.functions.is_empty() {
        out.push_str("## Procedimentos & Funções\n");
        for f in &m.functions {
            let ps = f.params.iter().map(|(n, t)| format!("{n}: {t}")).collect::<Vec<_>>().join(", ");
            let rt = f.return_type.as_deref().map(|t| format!(": {t}")).unwrap_or_default();
            out.push_str(&format!("- `{}({ps}){rt}`\n", f.name));
        }
    }
    out
}

pub fn emit_ir(src: &str) -> String {
    let Ok(m) = parse_module(src) else {
        return "; IR generation aborted due to syntax error".into();
    };
    let arch = if m.archetype.is_empty() { "SCRIPT" } else { &m.archetype };
    let name = if m.name.is_empty() { "top_level" } else { &m.name };
    let mut out = format!("; THZ-Lang IR (Rust Native Backend — Zero JVM)\nmodule @{name} ; archetype {arch}\n\n");

    for st in &m.structs {
        let fs = st.fields.iter().map(|(n, t)| format!("{n}:{t}")).collect::<Vec<_>>().join(", ");
        out.push_str(&format!("type %{} = struct {{ {fs} }}\n", st.name));
    }
    for r in &m.rules {
        for op in &r.operations {
            out.push_str(&format!("\nrule @{}.{}() {{\n", r.name, op.name));
            for line in &op.body {
                out.push_str(&format!("  instr ; {line}\n"));
            }
            out.push_str("  ret\n}\n");
        }
    }
    for f in &m.functions {
        out.push_str(&format!("\nfunc @{}() {{\n", f.name));
        for line in &f.body {
            out.push_str(&format!("  instr ; {line}\n"));
        }
        out.push_str("  ret\n}\n");
    }
    if !m.top_level_stmts.is_empty() {
        out.push_str("\nfunc @__top_level__() {\n");
        for line in &m.top_level_stmts {
            out.push_str(&format!("  instr ; {line}\n"));
        }
        out.push_str("  ret\n}\n");
    }
    out
}

/// Native pure-Rust tree-walking interpreter for authentic THZ-Lang programs (zero JVM!).
pub fn run_native(src: &str) -> Result<Vec<String>, Diagnostic> {
    let m = parse_module(src)?;
    let mut stdout = Vec::new();
    let mut env: HashMap<String, String> = HashMap::new();
    let mut funcs: HashMap<String, &ThzFunction> = HashMap::new();

    for f in &m.functions {
        funcs.insert(f.name.clone(), f);
    }
    for r in &m.rules {
        for op in &r.operations {
            funcs.insert(format!("{}.{}", r.name, op.name), op);
            funcs.entry(op.name.clone()).or_insert(op);
        }
    }

    let entry = funcs
        .get("Principal")
        .or_else(|| funcs.get("main"))
        .or_else(|| funcs.get("AoIniciar"))
        .or_else(|| funcs.get("Executar"))
        .copied();

    if let Some(entry_fn) = entry {
        eval_body(&entry_fn.body, &funcs, &mut env, &mut stdout);
    } else if !m.top_level_stmts.is_empty() {
        eval_body(&m.top_level_stmts, &funcs, &mut env, &mut stdout);
    } else {
        stdout.push("[INFO] Módulo THZ-Lang analisado com sucesso (nenhum ponto de entrada executável encontrado).".into());
    }
    Ok(stdout)
}

fn eval_body(
    lines: &[String],
    funcs: &HashMap<String, &ThzFunction>,
    env: &mut HashMap<String, String>,
    stdout: &mut Vec<String>,
) -> Option<String> {
    for raw in lines {
        let line = raw.trim().trim_end_matches(';');
        if line.is_empty() || matches!(line, "INICIO" | "FIM" | "FIM_SE" | "FIM_PARA" | "FIM_ENQUANTO") {
            continue;
        }

        // Return
        if let Some(ret) = line
            .strip_prefix("RETORNE ")
            .or_else(|| line.strip_prefix("RETORNAR "))
            .or_else(|| line.strip_prefix("retorne "))
            .or_else(|| line.strip_prefix("return "))
        {
            return Some(eval_expr(ret, funcs, env, stdout));
        }

        // Output: EXIBA expr | print expr | print(expr) | println(expr)
        if let Some(expr) = line.strip_prefix("EXIBA ").or_else(|| line.strip_prefix("print ")) {
            let val = eval_expr(expr, funcs, env, stdout);
            stdout.push(val);
            continue;
        }
        if let Some(inner) = strip_call(line, "print")
            .or_else(|| strip_call(line, "println"))
            .or_else(|| strip_call(line, "IMPRIMIR"))
        {
            let val = eval_expr(inner, funcs, env, stdout);
            stdout.push(val);
            continue;
        }

        // Variable declarations: VARIAVEL x: T <- expr | val x = expr | var x = expr | let x = expr | x := expr
        if let Some(rest) = line
            .strip_prefix("VARIAVEL ")
            .or_else(|| line.strip_prefix("val "))
            .or_else(|| line.strip_prefix("var "))
            .or_else(|| line.strip_prefix("let "))
        {
            let sep = if rest.contains("<-") { "<-" } else { "=" };
            if let Some((lhs, rhs)) = rest.split_once(sep) {
                let vname = lhs.split(':').next().unwrap_or(lhs).trim();
                let val = eval_expr(rhs.trim(), funcs, env, stdout);
                env.insert(vname.to_string(), val);
                continue;
            }
        }
        if let Some((lhs, rhs)) = line.split_once(":=").or_else(|| line.split_once("<-")) {
            let vname = lhs.split(':').next().unwrap_or(lhs).trim();
            if vname.chars().all(|c| c.is_alphanumeric() || c == '_') {
                let val = eval_expr(rhs.trim(), funcs, env, stdout);
                env.insert(vname.to_string(), val);
                continue;
            }
        }

        // TELA.* UI calls
        if line.starts_with("TELA.") || line.starts_with("UI.") {
            stdout.push(format!("[TELA] {line}"));
            continue;
        }

        // CHAMAR Op() or direct call
        let call_expr = line.strip_prefix("CHAMAR ").unwrap_or(line).trim();
        if call_expr.ends_with(')') && call_expr.contains('(') {
            let _ = eval_expr(call_expr, funcs, env, stdout);
        }
    }
    None
}

fn eval_expr(
    expr: &str,
    funcs: &HashMap<String, &ThzFunction>,
    env: &HashMap<String, String>,
    stdout: &mut Vec<String>,
) -> String {
    let e = expr.trim();
    if e.contains('+') {
        let parts = split_plus(e);
        if parts.len() > 1 {
            return parts.into_iter().map(|p| eval_expr(&p, funcs, env, stdout)).collect::<String>();
        }
    }
    if e.len() >= 2 && ((e.starts_with('"') && e.ends_with('"')) || (e.starts_with('\'') && e.ends_with('\''))) {
        return e[1..e.len() - 1].to_string();
    }
    if let Some(v) = env.get(e) {
        return v.clone();
    }

    // Stdlib helpers: TEXTO.comprimento / TEXTO.aparar / TELA.renderizarFormulario
    if let Some(arg) = strip_call(e, "TEXTO.comprimento") {
        return eval_expr(arg, funcs, env, stdout).chars().count().to_string();
    }
    if let Some(arg) = strip_call(e, "TEXTO.aparar") {
        return eval_expr(arg, funcs, env, stdout).trim().to_string();
    }
    if let Some(args) = strip_call(e, "TELA.renderizarFormulario") {
        stdout.push(format!("[TELA] Renderizando formulário ({args})"));
        return format!("Formulário renderizado ({args})");
    }

    // Function / Operation call: Nome(...) or Regra.Operacao(...)
    if let Some(open) = e.find('(') {
        if e.ends_with(')') {
            let fname = e[..open].trim();
            let args_raw = &e[open + 1..e.len() - 1];
            if let Some(func) = funcs.get(fname) {
                let mut local = env.clone();
                if !args_raw.trim().is_empty() {
                    let arg_vals: Vec<&str> = args_raw.split(',').collect();
                    for ((pname, _), aval) in func.params.iter().zip(arg_vals.iter()) {
                        local.insert(pname.clone(), eval_expr(aval, funcs, env, stdout));
                    }
                }
                if let Some(ret) = eval_body(&func.body, funcs, &mut local, stdout) {
                    return ret;
                }
                return String::new();
            }
        }
    }
    e.to_string()
}

fn strip_call<'a>(line: &'a str, name: &str) -> Option<&'a str> {
    let rest = line.strip_prefix(name)?.trim_start();
    let inner = rest.strip_prefix('(')?.strip_suffix(')')?;
    Some(inner)
}

fn split_plus(s: &str) -> Vec<String> {
    let mut parts = Vec::new();
    let mut cur = String::new();
    let mut in_dq = false;
    for ch in s.chars() {
        if ch == '"' {
            in_dq = !in_dq;
            cur.push(ch);
        } else if ch == '+' && !in_dq {
            parts.push(cur.trim().to_string());
            cur.clear();
        } else {
            cur.push(ch);
        }
    }
    if !cur.trim().is_empty() {
        parts.push(cur.trim().to_string());
    }
    parts
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_checks_audits_and_runs_foundational_thz() {
        let src = r#"
PROGRAMA CadastroCliente

METADADOS_ARQUITETURA
    DOMINIO: "AtendimentoAoCliente"
    CAMADA: "InterfaceGrafica"
    CONFORMIDADE: "LGPD-Art7"
FIM_METADADOS

ESTRUTURA FormularioCliente
    nome: TEXTO
    limiteCredito: DECIMAL(12, 2)
FIM_ESTRUTURA

REGRA_NEGOCIO ValidacaoCadastro
    IDENTIFICADOR_REGRA: "RN-CAD-001"
    RASTREIO_REQUISITO: "REQ-ONBOARDING-101"

    CONTRATO_ENTRADA
        EXIGE TEXTO.comprimento(nome) >= 3
    FIM_CONTRATO_ENTRADA

    OPERACAO Salvar(nome: TEXTO): TEXTO
    INICIO
        EXIBA "[CADASTRO] Cliente: " + nome
        RETORNE "OK: " + nome
    FIM
FIM_REGRA_NEGOCIO

PROCEDIMENTO Principal()
INICIO
    VARIAVEL status: TEXTO <- ValidacaoCadastro.Salvar("Lucas Thomaz")
    EXIBA status
FIM

FIM_PROGRAMA
"#;
        assert!(check(src).is_empty(), "Unexpected diags: {:?}", check(src));
        let out = run_native(src).unwrap();
        assert_eq!(out, vec!["[CADASTRO] Cliente: Lucas Thomaz", "OK: Lucas Thomaz"]);
        assert!(emit_ir(src).contains("module @CadastroCliente ; archetype PROGRAMA"));
        assert!(docgen(src).contains("ValidacaoCadastro"));
        assert!(audit(src)[0].contains("Audit OK — PROGRAMA `CadastroCliente`"));
    }

    #[test]
    fn parses_checks_and_runs_modern_thz() {
        let src = r#"
programa ContatoSuporteModerno {
    metadados {
        DOMINIO: "AtendimentoAoCliente"
    }
    struct FormularioContato {
        nome: String,
        email: String
    }
    regra CanalContato {
        exige TEXTO.comprimento(nome) >= 3
        operacao Enviar(nome: String): String {
            print "Enviado para: " + nome
            retorne "OK"
        }
    }
    fn main(): Int {
        CanalContato.Enviar("ThrustIDE")
        retorne 0
    }
}
"#;
        assert!(check(src).is_empty(), "Unexpected diags: {:?}", check(src));
        let out = run_native(src).unwrap();
        assert_eq!(out, vec!["Enviado para: ThrustIDE"]);
    }

    #[test]
    fn parses_and_checks_tela_thzui() {
        let src = r#"
TELA DashboardFaturamento

METADADOS_ARQUITETURA
    DOMINIO: "Vendas"
    CAMADA: "Apresentacao"
FIM_METADADOS

PROCEDIMENTO MontarInterface()
INICIO
    TELA.criarContainer("raiz", "CONTAINER")
    TELA.adicionarBotao("btn_filtrar", "Filtrar", "AplicarFiltro")
    TELA.exibir("DashboardFaturamento")
FIM

FIM_TELA
"#;
        assert!(check(src).is_empty(), "Unexpected diags: {:?}", check(src));
        let m = parse_module(src).unwrap();
        assert_eq!(m.archetype, "TELA");
        assert_eq!(m.name, "DashboardFaturamento");
    }

    #[test]
    fn parses_pure_thz_form_code_behind() {
        let src = r#"
PROGRAMA PontoDeVenda

METADADOS_ARQUITETURA
    DOMINIO: "Varejo"
    CAMADA: "InterfaceGrafica"
FIM_METADADOS

REGRA_NEGOCIO PdvEventos
    OPERACAO on_btn_1_click()
    INICIO
        VARIAVEL total: TEXTO <- "10.00"
        EXIBA "Total: " + total
    FIM
FIM_REGRA_NEGOCIO

FIM_PROGRAMA
"#;
        assert!(check(src).is_empty());
        let m = parse_module(src).unwrap();
        assert_eq!(m.rules.len(), 1);
        assert_eq!(m.rules[0].operations[0].name, "on_btn_1_click");
    }
}
