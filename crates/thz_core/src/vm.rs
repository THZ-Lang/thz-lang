//! Real pure-Rust THZ-Lang Virtual Machine (`ThzVm`).
//! Executes authentic `.thz` code-behind and standalone programs with:
//! - Persistent `CAMPO` fields across UI events
//! - Full recursive-descent expression evaluator (arithmetic, logic, comparisons, strings, records)
//! - Nested `SE/SENAO/FIM_SE`, `ENQUANTO/FIM_ENQUANTO`, `PARA/FIM_PARA`
//! - Real `EXIGE` / `GARANTE` / `FALHAR_COM` contract enforcement
//! - Live `ThzHost` bridge for UI widgets (`UI.*`, `TELA.*`), SQLite (`BANCO.*`), `TEXTO.*`, `MATEMATICA.*`, and OS telemetry (`SISTEMA.*`)

use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq)]
pub enum ThzValue {
    Int(i64),
    Float(f64),
    Text(String),
    Bool(bool),
    Record(HashMap<String, ThzValue>),
    List(Vec<ThzValue>),
    Null,
}

impl ThzValue {
    pub fn as_text(&self) -> String {
        match self {
            ThzValue::Int(i) => i.to_string(),
            ThzValue::Float(f) => {
                if (f.fract()).abs() < 1e-9 {
                    format!("{:.0}", f)
                } else {
                    format!("{:.2}", f)
                }
            }
            ThzValue::Text(s) => s.clone(),
            ThzValue::Bool(b) => if *b { "VERDADEIRO" } else { "FALSO" }.into(),
            ThzValue::Record(m) => format!("{:?}", m),
            ThzValue::List(l) => format!("[{} itens]", l.len()),
            ThzValue::Null => "NULO".into(),
        }
    }

    pub fn as_f64(&self) -> f64 {
        match self {
            ThzValue::Int(i) => *i as f64,
            ThzValue::Float(f) => *f,
            ThzValue::Text(s) => s.trim().parse::<f64>().unwrap_or(0.0),
            ThzValue::Bool(b) => if *b { 1.0 } else { 0.0 },
            _ => 0.0,
        }
    }

    pub fn as_i64(&self) -> i64 {
        match self {
            ThzValue::Int(i) => *i,
            ThzValue::Float(f) => *f as i64,
            ThzValue::Text(s) => s.trim().parse::<i64>().unwrap_or(0),
            ThzValue::Bool(b) => if *b { 1 } else { 0 },
            _ => 0,
        }
    }

    pub fn as_bool(&self) -> bool {
        match self {
            ThzValue::Bool(b) => *b,
            ThzValue::Int(i) => *i != 0,
            ThzValue::Float(f) => *f != 0.0,
            ThzValue::Text(s) => !s.is_empty() && !s.eq_ignore_ascii_case("FALSO") && s != "0",
            ThzValue::List(l) => !l.is_empty(),
            ThzValue::Record(m) => !m.is_empty(),
            ThzValue::Null => false,
        }
    }
}

pub trait ThzHost {
    fn ui_get_text(&self, widget: &str) -> String;
    fn ui_get_number(&self, widget: &str) -> f64;
    fn ui_get_bool(&self, widget: &str) -> bool;
    fn ui_grid_row_count(&self, widget: &str) -> usize;
    fn ui_set_text(&mut self, widget: &str, val: String);
    fn ui_set_number(&mut self, widget: &str, val: f64);
    fn ui_clear_grid(&mut self, widget: &str);
    fn ui_set_grid(&mut self, widget: &str, cols: Vec<String>, rows: Vec<Vec<String>>);
    fn ui_append_grid_row(&mut self, widget: &str, row: Vec<String>);
    fn ui_alert(&mut self, title: &str, msg: String);
    fn db_exec(&mut self, sql: &str, params: &[String]) -> i64;
    fn db_query(&mut self, sql: &str, params: &[String]) -> (Vec<String>, Vec<Vec<String>>);
    fn db_scalar(&mut self, sql: &str, params: &[String]) -> f64;
    fn sys_cpu(&self) -> f64;
    fn sys_memory(&self) -> f64;
    fn sys_disk(&self) -> f64;
    fn sys_exit(&mut self);
    fn log(&mut self, msg: &str);
}

#[derive(Debug, Clone)]
struct FieldDecl {
    name: String,
    default_expr: String,
}

#[derive(Debug, Clone)]
struct OpDecl {
    params: Vec<String>,
    exige: Vec<String>,
    garante: Vec<String>,
    body: Vec<String>,
}

enum Flow {
    None,
    Return(ThzValue),
    Fail(String),
}

pub struct ThzVm {
    field_decls: Vec<FieldDecl>,
    pub fields: HashMap<String, ThzValue>,
    ops: HashMap<String, OpDecl>,
}

impl ThzVm {
    pub fn from_source(src: &str) -> Result<Self, String> {
        let mut field_decls = Vec::new();
        let mut ops = HashMap::new();
        let lines: Vec<&str> = src.lines().collect();
        let mut i = 0usize;

        let mut rule_name = String::new();
        let mut rule_exige: Vec<String> = Vec::new();
        let mut rule_garante: Vec<String> = Vec::new();

        while i < lines.len() {
            let t = strip_comment(lines[i]);
            if t.is_empty() {
                i += 1;
                continue;
            }
            if let Some(rest) = t.strip_prefix("CAMPO ") {
                let sep = if rest.contains("<-") { "<-" } else { "=" };
                if let Some((lhs, rhs)) = rest.split_once(sep) {
                    let fname = lhs.split(':').next().unwrap_or(lhs).trim().to_string();
                    field_decls.push(FieldDecl {
                        name: fname,
                        default_expr: rhs.trim().to_string(),
                    });
                }
                i += 1;
                continue;
            }
            if let Some(r) = t.strip_prefix("REGRA_NEGOCIO ").or_else(|| t.strip_prefix("regra ")) {
                rule_name = r.trim_end_matches('{').trim().to_string();
                rule_exige.clear();
                rule_garante.clear();
                i += 1;
                continue;
            }
            if t == "FIM_REGRA_NEGOCIO" {
                rule_name.clear();
                rule_exige.clear();
                rule_garante.clear();
                i += 1;
                continue;
            }
            if let Some(cond) = t.strip_prefix("EXIGE:").or_else(|| t.strip_prefix("EXIGE ")).or_else(|| t.strip_prefix("exige ")) {
                rule_exige.push(cond.trim().to_string());
                i += 1;
                continue;
            }
            if let Some(cond) = t.strip_prefix("GARANTE:").or_else(|| t.strip_prefix("GARANTE ")).or_else(|| t.strip_prefix("garante ")) {
                rule_garante.push(cond.trim().to_string());
                i += 1;
                continue;
            }
            if let Some(rest) = t
                .strip_prefix("OPERACAO ")
                .or_else(|| t.strip_prefix("PROCEDIMENTO "))
                .or_else(|| t.strip_prefix("FUNCAO "))
                .or_else(|| t.strip_prefix("operacao "))
                .or_else(|| t.strip_prefix("procedimento "))
                .or_else(|| t.strip_prefix("fn "))
            {
                if let Some(open) = rest.find('(') {
                    let op_name = rest[..open].trim().to_string();
                    let close = rest[open + 1..].find(')').map(|p| open + 1 + p).unwrap_or(rest.len());
                    let raw_params = rest[open + 1..close].trim();
                    let params: Vec<String> = if raw_params.is_empty() {
                        Vec::new()
                    } else {
                        raw_params
                            .split(',')
                            .map(|p| p.split(':').next().unwrap_or(p).trim().to_string())
                            .filter(|s| !s.is_empty())
                            .collect()
                    };
                    let is_brace = t.contains('{');
                    let mut body = Vec::new();
                    i += 1;
                    if is_brace {
                        let mut depth = 1i32;
                        while i < lines.len() && depth > 0 {
                            let bt = strip_comment(lines[i]);
                            depth += bt.chars().filter(|&c| c == '{').count() as i32
                                - bt.chars().filter(|&c| c == '}').count() as i32;
                            if depth <= 0 {
                                i += 1;
                                break;
                            }
                            if !bt.is_empty() {
                                body.push(bt.to_string());
                            }
                            i += 1;
                        }
                    } else {
                        while i < lines.len() && !strip_comment(lines[i]).eq_ignore_ascii_case("INICIO") {
                            let lt = strip_comment(lines[i]);
                            if lt == "FIM" || lt == "FIM_FUNCAO" {
                                break;
                            }
                            i += 1;
                        }
                        if i < lines.len() && strip_comment(lines[i]).eq_ignore_ascii_case("INICIO") {
                            i += 1;
                        }
                        while i < lines.len() {
                            let lt = strip_comment(lines[i]);
                            if lt == "FIM" || lt == "FIM_FUNCAO" {
                                i += 1;
                                break;
                            }
                            if !lt.is_empty() {
                                body.push(lt.to_string());
                            }
                            i += 1;
                        }
                    }
                    let op = OpDecl {
                        params,
                        exige: rule_exige.clone(),
                        garante: rule_garante.clone(),
                        body,
                    };
                    if !rule_name.is_empty() {
                        ops.insert(format!("{rule_name}.{op_name}"), op.clone());
                    }
                    ops.insert(op_name, op);
                    continue;
                }
            }
            i += 1;
        }

        Ok(Self {
            field_decls,
            fields: HashMap::new(),
            ops,
        })
    }

    pub fn has_operation(&self, name: &str) -> bool {
        self.ops.contains_key(name)
    }

    pub fn init_fields(&mut self, host: &mut dyn ThzHost) {
        let decls = self.field_decls.clone();
        for f in decls {
            let mut locals = HashMap::new();
            let val = self.eval_expr(&f.default_expr, &mut locals, host);
            self.fields.insert(f.name, val);
        }
    }

    pub fn call_event(&mut self, host: &mut dyn ThzHost, name: &str) -> Result<ThzValue, String> {
        self.call_op(name, Vec::new(), host)
    }

    fn call_op(&mut self, name: &str, args: Vec<ThzValue>, host: &mut dyn ThzHost) -> Result<ThzValue, String> {
        let Some(op) = self.ops.get(name).cloned() else {
            return Ok(ThzValue::Null);
        };
        let mut locals: HashMap<String, ThzValue> = HashMap::new();
        for (p, v) in op.params.iter().zip(args.into_iter()) {
            locals.insert(p.clone(), v);
        }

        for cond in &op.exige {
            let ok = self.eval_expr(cond, &mut locals, host).as_bool();
            if !ok {
                let msg = format!("[CONTRATO EXIGE] Violação em `{name}`: {cond}");
                host.log(&msg);
                return Err(msg);
            }
        }

        let res = match self.exec_block(&op.body, &mut locals, host)? {
            Flow::Return(v) => v,
            Flow::Fail(e) => {
                host.log(&format!("[CONTRATO] {e}"));
                return Err(e);
            }
            Flow::None => ThzValue::Null,
        };

        if !op.garante.is_empty() {
            locals.insert("RESULTADO".into(), res.clone());
            for cond in &op.garante {
                let ok = self.eval_expr(cond, &mut locals, host).as_bool();
                if !ok {
                    let msg = format!("[CONTRATO GARANTE] Violação em `{name}`: {cond}");
                    host.log(&msg);
                    return Err(msg);
                }
            }
        }
        Ok(res)
    }

    fn exec_block(
        &mut self,
        lines: &[String],
        locals: &mut HashMap<String, ThzValue>,
        host: &mut dyn ThzHost,
    ) -> Result<Flow, String> {
        let mut i = 0usize;
        while i < lines.len() {
            let line = lines[i].trim().trim_end_matches(';');
            if line.is_empty() {
                i += 1;
                continue;
            }

            // SE ... ENTAO ... [SENAO ...] FIM_SE
            if let Some(cond_raw) = line.strip_prefix("SE ").and_then(|s| s.strip_suffix(" ENTAO")) {
                let (then_body, else_body, next_i) = split_if_block(lines, i + 1);
                let cond_val = self.eval_expr(cond_raw, locals, host).as_bool();
                let flow = if cond_val {
                    self.exec_block(&then_body, locals, host)?
                } else if !else_body.is_empty() {
                    self.exec_block(&else_body, locals, host)?
                } else {
                    Flow::None
                };
                if !matches!(flow, Flow::None) {
                    return Ok(flow);
                }
                i = next_i;
                continue;
            }

            // ENQUANTO cond FACA ... FIM_ENQUANTO
            if let Some(cond_raw) = line.strip_prefix("ENQUANTO ").and_then(|s| s.strip_suffix(" FACA")) {
                let (loop_body, next_i) = collect_loop_block(lines, i + 1, "ENQUANTO ", "FIM_ENQUANTO");
                let mut iters = 0usize;
                while self.eval_expr(cond_raw, locals, host).as_bool() && iters < 100_000 {
                    iters += 1;
                    let flow = self.exec_block(&loop_body, locals, host)?;
                    if !matches!(flow, Flow::None) {
                        return Ok(flow);
                    }
                }
                i = next_i;
                continue;
            }

            // PARA var DE inicio ATE fim [PASSO p] FACA ... FIM_PARA
            if let Some(rest) = line.strip_prefix("PARA ").and_then(|s| s.strip_suffix(" FACA")) {
                let (loop_body, next_i) = collect_loop_block(lines, i + 1, "PARA ", "FIM_PARA");
                if let Some((vname, range_part)) = rest.split_once(" DE ") {
                    let vname = vname.trim().to_string();
                    let (bounds_part, step_raw) = if let Some((b, s)) = range_part.split_once(" PASSO ") {
                        (b, Some(s))
                    } else {
                        (range_part, None)
                    };
                    if let Some((start_raw, end_raw)) = bounds_part.split_once(" ATE ") {
                        let start = self.eval_expr(start_raw, locals, host).as_i64();
                        let end = self.eval_expr(end_raw, locals, host).as_i64();
                        let step = step_raw
                            .map(|s| self.eval_expr(s, locals, host).as_i64())
                            .unwrap_or(1)
                            .max(1);
                        let mut cur = start;
                        while cur <= end {
                            locals.insert(vname.clone(), ThzValue::Int(cur));
                            let flow = self.exec_block(&loop_body, locals, host)?;
                            if !matches!(flow, Flow::None) {
                                return Ok(flow);
                            }
                            cur += step;
                        }
                    }
                }
                i = next_i;
                continue;
            }

            // RETORNE / RETORNAR / return
            if line == "RETORNE" || line == "RETORNAR" || line == "return" || line == "retorne" {
                return Ok(Flow::Return(ThzValue::Null));
            }
            if let Some(expr) = line
                .strip_prefix("RETORNE ")
                .or_else(|| line.strip_prefix("RETORNAR "))
                .or_else(|| line.strip_prefix("retorne "))
                .or_else(|| line.strip_prefix("return "))
            {
                let v = self.eval_expr(expr, locals, host);
                return Ok(Flow::Return(v));
            }

            // FALHAR_COM(expr)
            if let Some(inner) = strip_call(line, "FALHAR_COM") {
                let msg = self.eval_expr(inner, locals, host).as_text();
                return Ok(Flow::Fail(msg));
            }

            // EXIBA / print
            if let Some(expr) = line.strip_prefix("EXIBA ").or_else(|| line.strip_prefix("print ")) {
                let v = self.eval_expr(expr, locals, host).as_text();
                host.log(&v);
                i += 1;
                continue;
            }

            // VARIAVEL / val / var / let
            if let Some(rest) = line
                .strip_prefix("VARIAVEL ")
                .or_else(|| line.strip_prefix("val "))
                .or_else(|| line.strip_prefix("var "))
                .or_else(|| line.strip_prefix("let "))
            {
                let sep = if rest.contains("<-") { "<-" } else { "=" };
                if let Some((lhs, rhs)) = rest.split_once(sep) {
                    let vname = lhs.split(':').next().unwrap_or(lhs).trim().to_string();
                    let val = self.eval_expr(rhs.trim(), locals, host);
                    locals.insert(vname, val);
                }
                i += 1;
                continue;
            }

            // Assignment: self.field <- expr | var <- expr | var := expr
            if let Some((lhs, rhs)) = line.split_once("<-").or_else(|| line.split_once(":=")) {
                let target = lhs.trim();
                let val = self.eval_expr(rhs.trim(), locals, host);
                if let Some(fname) = target.strip_prefix("self.") {
                    self.fields.insert(fname.to_string(), val);
                } else if self.fields.contains_key(target) && !locals.contains_key(target) {
                    self.fields.insert(target.to_string(), val);
                } else {
                    locals.insert(target.to_string(), val);
                }
                i += 1;
                continue;
            }

            // CHAMAR Op(...)
            let call_target = line.strip_prefix("CHAMAR ").unwrap_or(line).trim();
            let _ = self.eval_expr(call_target, locals, host);
            i += 1;
        }
        Ok(Flow::None)
    }

    fn eval_expr(
        &mut self,
        raw: &str,
        locals: &mut HashMap<String, ThzValue>,
        host: &mut dyn ThzHost,
    ) -> ThzValue {
        let tokens = lex_expr(raw);
        let mut p = ExprParser { tokens: &tokens, pos: 0 };
        p.parse_or(self, locals, host)
    }

    fn eval_call(
        &mut self,
        name: &str,
        args: Vec<ThzValue>,
        host: &mut dyn ThzHost,
    ) -> ThzValue {
        match name {
            "UI.ler" => {
                let w = args.first().map(|v| v.as_text()).unwrap_or_default();
                ThzValue::Text(host.ui_get_text(&w))
            }
            "UI.ler_numero" => {
                let w = args.first().map(|v| v.as_text()).unwrap_or_default();
                ThzValue::Float(host.ui_get_number(&w))
            }
            "UI.ler_booleano" => {
                let w = args.first().map(|v| v.as_text()).unwrap_or_default();
                ThzValue::Bool(host.ui_get_bool(&w))
            }
            "UI.grade_vazia" => {
                let w = args.first().map(|v| v.as_text()).unwrap_or_default();
                ThzValue::Bool(host.ui_grid_row_count(&w) == 0)
            }
            "UI.contar_linhas" => {
                let w = args.first().map(|v| v.as_text()).unwrap_or_default();
                ThzValue::Int(host.ui_grid_row_count(&w) as i64)
            }
            "UI.definir" => {
                if args.len() >= 2 {
                    host.ui_set_text(&args[0].as_text(), args[1].as_text());
                }
                ThzValue::Null
            }
            "UI.definir_numero" => {
                if args.len() >= 2 {
                    host.ui_set_number(&args[0].as_text(), args[1].as_f64());
                }
                ThzValue::Null
            }
            "UI.limpar_grade" => {
                if let Some(w) = args.first() {
                    host.ui_clear_grid(&w.as_text());
                }
                ThzValue::Null
            }
            "UI.carregar_grade" => {
                if args.len() >= 2 {
                    let g = args[0].as_text();
                    let sql = args[1].as_text();
                    let (cols, rows) = host.db_query(&sql, &[]);
                    host.ui_set_grid(&g, cols, rows);
                }
                ThzValue::Null
            }
            "UI.adicionar_linha" => {
                if args.len() >= 2 {
                    let g = args[0].as_text();
                    let row: Vec<String> = args[1..].iter().map(|a| a.as_text()).collect();
                    host.ui_append_grid_row(&g, row);
                }
                ThzValue::Null
            }
            "UI.carregar_kanban" => {
                if args.len() >= 4 {
                    let (c1, c2, c3, prg) = (
                        args[0].as_text(),
                        args[1].as_text(),
                        args[2].as_text(),
                        args[3].as_text(),
                    );
                    let (_, rows) = host.db_query("SELECT id, title, status FROM tasks ORDER BY id DESC", &[]);
                    let (mut td, mut ip, mut dn) = (Vec::new(), Vec::new(), Vec::new());
                    for r in rows {
                        if r.len() < 3 {
                            continue;
                        }
                        let line = format!("#{}  {}", r[0], r[1]);
                        match r[2].as_str() {
                            "In Progress" => ip.push(line),
                            "Done" => dn.push(line),
                            _ => td.push(line),
                        }
                    }
                    let tot = (td.len() + ip.len() + dn.len()).max(1);
                    host.ui_set_number(&prg, dn.len() as f64 / tot as f64);
                    host.ui_set_text(&c1, format!("To Do ({})\n\n{}", td.len(), if td.is_empty() { "(vazio)".into() } else { td.join("\n") }));
                    host.ui_set_text(&c2, format!("In Progress ({})\n\n{}", ip.len(), if ip.is_empty() { "(vazio)".into() } else { ip.join("\n") }));
                    host.ui_set_text(&c3, format!("Done ({})\n\n{}", dn.len(), if dn.is_empty() { "(vazio)".into() } else { dn.join("\n") }));
                }
                ThzValue::Null
            }
            "UI.adicionar_item_pdv" => {
                if args.len() >= 5 {
                    let (txt, num, grid, card, sbar) = (
                        args[0].as_text(),
                        args[1].as_text(),
                        args[2].as_text(),
                        args[3].as_text(),
                        args[4].as_text(),
                    );
                    let q = host.ui_get_text(&txt).trim().to_string();
                    let qty = host.ui_get_number(&num).max(1.0) as i64;
                    let pat = format!("%{q}%");
                    let (_, rows) = host.db_query(
                        "SELECT sku, name, price FROM products WHERE sku LIKE ?1 OR name LIKE ?1 LIMIT 1",
                        &[pat],
                    );
                    if let Some(r) = rows.first() {
                        if r.len() >= 3 {
                            let price = r[2].parse::<f64>().unwrap_or(0.0);
                            let sub = price * qty as f64;
                            let prev = self.fields.get("total").map(|v| v.as_f64()).unwrap_or(0.0);
                            let new_total = prev + sub;
                            self.fields.insert("total".into(), ThzValue::Float(new_total));
                            let items_count = self.fields.get("_pdv_items").map(|v| v.as_i64()).unwrap_or(0) + 1;
                            self.fields.insert("_pdv_items".into(), ThzValue::Int(items_count));
                            host.ui_append_grid_row(
                                &grid,
                                vec![
                                    r[0].clone(),
                                    r[1].clone(),
                                    qty.to_string(),
                                    format!("{price:.2}"),
                                    format!("{sub:.2}"),
                                ],
                            );
                            host.ui_set_text(&txt, String::new());
                            host.ui_set_text(&card, format!("TOTAL: R$ {new_total:.2}\n\nItens: {items_count}"));
                            host.ui_set_text(&sbar, "Item adicionado ao carrinho.".into());
                        }
                    } else {
                        host.ui_set_text(&sbar, format!("Produto '{q}' não encontrado."));
                    }
                }
                ThzValue::Null
            }
            "TELA.alerta" => {
                let title = args.first().map(|v| v.as_text()).unwrap_or_else(|| "THZ-Lang".into());
                let msg = args.get(1).map(|v| v.as_text()).unwrap_or_default();
                host.ui_alert(&title, msg);
                ThzValue::Null
            }
            "BANCO.executar" => {
                let sql = args.first().map(|v| v.as_text()).unwrap_or_default();
                let params: Vec<String> = args.iter().skip(1).map(|v| v.as_text()).collect();
                ThzValue::Int(host.db_exec(&sql, &params))
            }
            "BANCO.contar" => {
                let tbl = args.first().map(|v| v.as_text()).unwrap_or_default();
                let n = host.db_scalar(&format!("SELECT COUNT(*) FROM {tbl}"), &[]);
                ThzValue::Int(n as i64)
            }
            "BANCO.scalar" | "BANCO.consultarValor" => {
                let sql = args.first().map(|v| v.as_text()).unwrap_or_default();
                let params: Vec<String> = args.iter().skip(1).map(|v| v.as_text()).collect();
                ThzValue::Float(host.db_scalar(&sql, &params))
            }
            "TEXTO.vazio" => {
                let s = args.first().map(|v| v.as_text()).unwrap_or_default();
                ThzValue::Bool(s.trim().is_empty())
            }
            "TEXTO.comprimento" => {
                let s = args.first().map(|v| v.as_text()).unwrap_or_default();
                ThzValue::Int(s.chars().count() as i64)
            }
            "TEXTO.aparar" => {
                let s = args.first().map(|v| v.as_text()).unwrap_or_default();
                ThzValue::Text(s.trim().to_string())
            }
            "TEXTO.maiusculo" => {
                let s = args.first().map(|v| v.as_text()).unwrap_or_default();
                ThzValue::Text(s.to_uppercase())
            }
            "TEXTO.minusculo" => {
                let s = args.first().map(|v| v.as_text()).unwrap_or_default();
                ThzValue::Text(s.to_lowercase())
            }
            "TEXTO.contem" => {
                let hay = args.first().map(|v| v.as_text()).unwrap_or_default();
                let needle = args.get(1).map(|v| v.as_text()).unwrap_or_default();
                ThzValue::Bool(hay.contains(&needle))
            }
            "TEXTO.formatar_moeda" => {
                let val = args.first().map(|v| v.as_f64()).unwrap_or(0.0);
                ThzValue::Text(format!("{val:.2}"))
            }
            "TEXTO.deInteiro" | "TEXTO.deDecimal" => {
                let v = args.first().map(|x| x.as_text()).unwrap_or_default();
                ThzValue::Text(v)
            }
            "MATEMATICA.arredondar" => {
                let v = args.first().map(|x| x.as_f64()).unwrap_or(0.0);
                ThzValue::Float(v.round())
            }
            "SISTEMA.cpu" => ThzValue::Float(host.sys_cpu()),
            "SISTEMA.memoria" => ThzValue::Float(host.sys_memory()),
            "SISTEMA.disco" => ThzValue::Float(host.sys_disk()),
            "SISTEMA.sair" => {
                host.sys_exit();
                ThzValue::Null
            }
            "IMPRIMIR" | "print" | "println" => {
                let msg = args.into_iter().map(|v| v.as_text()).collect::<Vec<_>>().join(" ");
                host.log(&msg);
                ThzValue::Null
            }
            _ => self.call_op(name, args, host).unwrap_or(ThzValue::Null),
        }
    }
}

fn strip_comment(line: &str) -> &str {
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

fn strip_call<'a>(line: &'a str, name: &str) -> Option<&'a str> {
    let rest = line.strip_prefix(name)?.trim_start();
    let inner = rest.strip_prefix('(')?.strip_suffix(')')?;
    Some(inner)
}

fn split_if_block(lines: &[String], start: usize) -> (Vec<String>, Vec<String>, usize) {
    let mut then_body = Vec::new();
    let mut else_body = Vec::new();
    let mut in_else = false;
    let mut depth = 1i32;
    let mut i = start;
    while i < lines.len() {
        let t = lines[i].trim();
        if t.starts_with("SE ") && t.ends_with(" ENTAO") {
            depth += 1;
        } else if t == "FIM_SE" {
            depth -= 1;
            if depth == 0 {
                return (then_body, else_body, i + 1);
            }
        } else if t == "SENAO" && depth == 1 {
            in_else = true;
            i += 1;
            continue;
        }
        if in_else {
            else_body.push(lines[i].clone());
        } else {
            then_body.push(lines[i].clone());
        }
        i += 1;
    }
    (then_body, else_body, i)
}

fn collect_loop_block(lines: &[String], start: usize, open_pfx: &str, close_kw: &str) -> (Vec<String>, usize) {
    let mut body = Vec::new();
    let mut depth = 1i32;
    let mut i = start;
    while i < lines.len() {
        let t = lines[i].trim();
        if t.starts_with(open_pfx) && t.ends_with(" FACA") {
            depth += 1;
        } else if t == close_kw {
            depth -= 1;
            if depth == 0 {
                return (body, i + 1);
            }
        }
        body.push(lines[i].clone());
        i += 1;
    }
    (body, i)
}

#[derive(Debug, Clone, PartialEq)]
enum ETok {
    Num(f64, bool), // value, is_float
    Str(String),
    Ident(String),
    LParen,
    RParen,
    Comma,
    Colon,
    Plus,
    Minus,
    Star,
    Slash,
    EqEq,
    BangEq,
    Lt,
    Le,
    Gt,
    Ge,
    And,
    Or,
    Not,
}

fn lex_expr(raw: &str) -> Vec<ETok> {
    let mut out = Vec::new();
    let chars: Vec<char> = raw.chars().collect();
    let mut i = 0usize;
    while i < chars.len() {
        let ch = chars[i];
        let next = chars.get(i + 1).copied();
        match ch {
            ' ' | '\t' | '\r' | '\n' => { i += 1; }
            '(' => { out.push(ETok::LParen); i += 1; }
            ')' => { out.push(ETok::RParen); i += 1; }
            ',' => { out.push(ETok::Comma); i += 1; }
            ':' => { out.push(ETok::Colon); i += 1; }
            '+' => { out.push(ETok::Plus); i += 1; }
            '-' => { out.push(ETok::Minus); i += 1; }
            '*' => { out.push(ETok::Star); i += 1; }
            '/' => { out.push(ETok::Slash); i += 1; }
            '=' if next == Some('=') => { out.push(ETok::EqEq); i += 2; }
            '=' => { out.push(ETok::EqEq); i += 1; }
            '!' if next == Some('=') => { out.push(ETok::BangEq); i += 2; }
            '!' => { out.push(ETok::Not); i += 1; }
            '<' if next == Some('=') => { out.push(ETok::Le); i += 2; }
            '<' => { out.push(ETok::Lt); i += 1; }
            '>' if next == Some('=') => { out.push(ETok::Ge); i += 2; }
            '>' => { out.push(ETok::Gt); i += 1; }
            '&' if next == Some('&') => { out.push(ETok::And); i += 2; }
            '|' if next == Some('|') => { out.push(ETok::Or); i += 2; }
            '"' | '\'' => {
                let q = ch;
                i += 1;
                let mut s = String::new();
                while i < chars.len() {
                    if chars[i] == '\\' && i + 1 < chars.len() {
                        s.push(match chars[i + 1] { 'n' => '\n', 't' => '\t', o => o });
                        i += 2;
                        continue;
                    }
                    if chars[i] == q { i += 1; break; }
                    s.push(chars[i]);
                    i += 1;
                }
                out.push(ETok::Str(s));
            }
            c if c.is_ascii_digit() => {
                let mut s = String::new();
                let mut is_float = false;
                while i < chars.len() && (chars[i].is_ascii_digit() || chars[i] == '.' || chars[i] == '_') {
                    if chars[i] == '.' { is_float = true; }
                    if chars[i] != '_' { s.push(chars[i]); }
                    i += 1;
                }
                out.push(ETok::Num(s.parse::<f64>().unwrap_or(0.0), is_float));
            }
            c if c.is_alphabetic() || c == '_' => {
                let mut s = String::new();
                while i < chars.len() && (chars[i].is_alphanumeric() || chars[i] == '_' || chars[i] == '.') {
                    s.push(chars[i]);
                    i += 1;
                }
                match s.as_str() {
                    "E" | "and" => out.push(ETok::And),
                    "OU" | "or" => out.push(ETok::Or),
                    "NAO" | "not" => out.push(ETok::Not),
                    _ => out.push(ETok::Ident(s)),
                }
            }
            _ => { i += 1; }
        }
    }
    out
}

struct ExprParser<'a> {
    tokens: &'a [ETok],
    pos: usize,
}

impl<'a> ExprParser<'a> {
    fn peek(&self) -> Option<&ETok> {
        self.tokens.get(self.pos)
    }

    fn parse_or(&mut self, vm: &mut ThzVm, locals: &mut HashMap<String, ThzValue>, host: &mut dyn ThzHost) -> ThzValue {
        let mut lhs = self.parse_and(vm, locals, host);
        while matches!(self.peek(), Some(ETok::Or)) {
            self.pos += 1;
            let rhs = self.parse_and(vm, locals, host);
            lhs = ThzValue::Bool(lhs.as_bool() || rhs.as_bool());
        }
        lhs
    }

    fn parse_and(&mut self, vm: &mut ThzVm, locals: &mut HashMap<String, ThzValue>, host: &mut dyn ThzHost) -> ThzValue {
        let mut lhs = self.parse_cmp(vm, locals, host);
        while matches!(self.peek(), Some(ETok::And)) {
            self.pos += 1;
            let rhs = self.parse_cmp(vm, locals, host);
            lhs = ThzValue::Bool(lhs.as_bool() && rhs.as_bool());
        }
        lhs
    }

    fn parse_cmp(&mut self, vm: &mut ThzVm, locals: &mut HashMap<String, ThzValue>, host: &mut dyn ThzHost) -> ThzValue {
        let lhs = self.parse_add(vm, locals, host);
        let op = match self.peek() {
            Some(ETok::EqEq) => Some(0),
            Some(ETok::BangEq) => Some(1),
            Some(ETok::Lt) => Some(2),
            Some(ETok::Le) => Some(3),
            Some(ETok::Gt) => Some(4),
            Some(ETok::Ge) => Some(5),
            _ => None,
        };
        if let Some(kind) = op {
            self.pos += 1;
            let rhs = self.parse_add(vm, locals, host);
            let res = match (&lhs, &rhs) {
                (ThzValue::Text(a), ThzValue::Text(b)) => match kind {
                    0 => a == b,
                    1 => a != b,
                    2 => a < b,
                    3 => a <= b,
                    4 => a > b,
                    _ => a >= b,
                },
                (ThzValue::Bool(a), ThzValue::Bool(b)) => match kind {
                    0 => a == b,
                    1 => a != b,
                    _ => false,
                },
                _ => {
                    let (a, b) = (lhs.as_f64(), rhs.as_f64());
                    match kind {
                        0 => (a - b).abs() < 1e-9,
                        1 => (a - b).abs() >= 1e-9,
                        2 => a < b,
                        3 => a <= b,
                        4 => a > b,
                        _ => a >= b,
                    }
                }
            };
            return ThzValue::Bool(res);
        }
        lhs
    }

    fn parse_add(&mut self, vm: &mut ThzVm, locals: &mut HashMap<String, ThzValue>, host: &mut dyn ThzHost) -> ThzValue {
        let mut lhs = self.parse_mul(vm, locals, host);
        while let Some(tok) = self.peek().cloned() {
            match tok {
                ETok::Plus => {
                    self.pos += 1;
                    let rhs = self.parse_mul(vm, locals, host);
                    lhs = match (&lhs, &rhs) {
                        (ThzValue::Text(_), _) | (_, ThzValue::Text(_)) => {
                            ThzValue::Text(format!("{}{}", lhs.as_text(), rhs.as_text()))
                        }
                        (ThzValue::Int(a), ThzValue::Int(b)) => ThzValue::Int(a + b),
                        _ => ThzValue::Float(lhs.as_f64() + rhs.as_f64()),
                    };
                }
                ETok::Minus => {
                    self.pos += 1;
                    let rhs = self.parse_mul(vm, locals, host);
                    lhs = match (&lhs, &rhs) {
                        (ThzValue::Int(a), ThzValue::Int(b)) => ThzValue::Int(a - b),
                        _ => ThzValue::Float(lhs.as_f64() - rhs.as_f64()),
                    };
                }
                _ => break,
            }
        }
        lhs
    }

    fn parse_mul(&mut self, vm: &mut ThzVm, locals: &mut HashMap<String, ThzValue>, host: &mut dyn ThzHost) -> ThzValue {
        let mut lhs = self.parse_unary(vm, locals, host);
        while let Some(tok) = self.peek().cloned() {
            match tok {
                ETok::Star => {
                    self.pos += 1;
                    let rhs = self.parse_unary(vm, locals, host);
                    lhs = match (&lhs, &rhs) {
                        (ThzValue::Int(a), ThzValue::Int(b)) => ThzValue::Int(a * b),
                        _ => ThzValue::Float(lhs.as_f64() * rhs.as_f64()),
                    };
                }
                ETok::Slash => {
                    self.pos += 1;
                    let rhs = self.parse_unary(vm, locals, host);
                    let d = rhs.as_f64();
                    lhs = ThzValue::Float(if d.abs() < 1e-12 { 0.0 } else { lhs.as_f64() / d });
                }
                _ => break,
            }
        }
        lhs
    }

    fn parse_unary(&mut self, vm: &mut ThzVm, locals: &mut HashMap<String, ThzValue>, host: &mut dyn ThzHost) -> ThzValue {
        match self.peek().cloned() {
            Some(ETok::Not) => {
                self.pos += 1;
                ThzValue::Bool(!self.parse_unary(vm, locals, host).as_bool())
            }
            Some(ETok::Minus) => {
                self.pos += 1;
                let v = self.parse_unary(vm, locals, host);
                match v {
                    ThzValue::Int(i) => ThzValue::Int(-i),
                    _ => ThzValue::Float(-v.as_f64()),
                }
            }
            _ => self.parse_primary(vm, locals, host),
        }
    }

    fn parse_primary(&mut self, vm: &mut ThzVm, locals: &mut HashMap<String, ThzValue>, host: &mut dyn ThzHost) -> ThzValue {
        let Some(tok) = self.peek().cloned() else {
            return ThzValue::Null;
        };
        match tok {
            ETok::Num(n, is_float) => {
                self.pos += 1;
                if is_float { ThzValue::Float(n) } else { ThzValue::Int(n as i64) }
            }
            ETok::Str(s) => {
                self.pos += 1;
                ThzValue::Text(s)
            }
            ETok::LParen => {
                self.pos += 1;
                let v = self.parse_or(vm, locals, host);
                if matches!(self.peek(), Some(ETok::RParen)) {
                    self.pos += 1;
                }
                v
            }
            ETok::Ident(id) => {
                self.pos += 1;
                match id.as_str() {
                    "VERDADEIRO" | "true" => return ThzValue::Bool(true),
                    "FALSO" | "false" => return ThzValue::Bool(false),
                    "NULO" | "null" => return ThzValue::Null,
                    "CRIAR" | "new" => {
                        if let Some(ETok::Ident(_ty)) = self.peek().cloned() {
                            self.pos += 1;
                            let mut map = HashMap::new();
                            if matches!(self.peek(), Some(ETok::LParen)) {
                                self.pos += 1;
                                while !matches!(self.peek(), None | Some(ETok::RParen)) {
                                    if let Some(ETok::Ident(k)) = self.peek().cloned() {
                                        self.pos += 1;
                                        if matches!(self.peek(), Some(ETok::Colon)) {
                                            self.pos += 1;
                                            let v = self.parse_or(vm, locals, host);
                                            map.insert(k, v);
                                        }
                                    } else {
                                        self.pos += 1;
                                    }
                                    if matches!(self.peek(), Some(ETok::Comma)) {
                                        self.pos += 1;
                                    }
                                }
                                if matches!(self.peek(), Some(ETok::RParen)) {
                                    self.pos += 1;
                                }
                            }
                            return ThzValue::Record(map);
                        }
                    }
                    _ => {}
                }

                // Function / namespace call
                if matches!(self.peek(), Some(ETok::LParen)) {
                    self.pos += 1;
                    let mut args = Vec::new();
                    while !matches!(self.peek(), None | Some(ETok::RParen)) {
                        args.push(self.parse_or(vm, locals, host));
                        if matches!(self.peek(), Some(ETok::Comma)) {
                            self.pos += 1;
                        } else {
                            break;
                        }
                    }
                    if matches!(self.peek(), Some(ETok::RParen)) {
                        self.pos += 1;
                    }
                    return vm.eval_call(&id, args, host);
                }

                // `self.field` or `record.field`
                if let Some(fname) = id.strip_prefix("self.") {
                    return vm.fields.get(fname).cloned().unwrap_or(ThzValue::Null);
                }
                if let Some((obj, field)) = id.split_once('.') {
                    if let Some(ThzValue::Record(map)) = locals.get(obj) {
                        return map.get(field).cloned().unwrap_or(ThzValue::Null);
                    }
                }
                locals
                    .get(&id)
                    .or_else(|| vm.fields.get(&id))
                    .cloned()
                    .unwrap_or(ThzValue::Null)
            }
            _ => {
                self.pos += 1;
                ThzValue::Null
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct MemoryTestHost {
        texts: HashMap<String, String>,
        numbers: HashMap<String, f64>,
        bools: HashMap<String, bool>,
        grids: HashMap<String, usize>,
        logs: Vec<String>,
        alerts: Vec<(String, String)>,
        exited: bool,
    }

    impl ThzHost for MemoryTestHost {
        fn ui_get_text(&self, widget: &str) -> String {
            self.texts.get(widget).cloned().unwrap_or_default()
        }
        fn ui_get_number(&self, widget: &str) -> f64 {
            self.numbers.get(widget).copied().unwrap_or(0.0)
        }
        fn ui_get_bool(&self, widget: &str) -> bool {
            self.bools.get(widget).copied().unwrap_or(false)
        }
        fn ui_grid_row_count(&self, widget: &str) -> usize {
            self.grids.get(widget).copied().unwrap_or(0)
        }
        fn ui_set_text(&mut self, widget: &str, val: String) {
            self.texts.insert(widget.into(), val);
        }
        fn ui_set_number(&mut self, widget: &str, val: f64) {
            self.numbers.insert(widget.into(), val);
        }
        fn ui_clear_grid(&mut self, _widget: &str) {}
        fn ui_set_grid(&mut self, _widget: &str, _cols: Vec<String>, _rows: Vec<Vec<String>>) {}
        fn ui_append_grid_row(&mut self, _widget: &str, _row: Vec<String>) {}
        fn ui_alert(&mut self, title: &str, msg: String) {
            self.alerts.push((title.into(), msg));
        }
        fn db_exec(&mut self, _sql: &str, _params: &[String]) -> i64 { 1 }
        fn db_query(&mut self, _sql: &str, _params: &[String]) -> (Vec<String>, Vec<Vec<String>>) {
            (Vec::new(), Vec::new())
        }
        fn db_scalar(&mut self, _sql: &str, _params: &[String]) -> f64 { 42.0 }
        fn sys_cpu(&self) -> f64 { 23.5 }
        fn sys_memory(&self) -> f64 { 61.0 }
        fn sys_disk(&self) -> f64 { 48.0 }
        fn sys_exit(&mut self) { self.exited = true; }
        fn log(&mut self, msg: &str) { self.logs.push(msg.into()); }
    }

    #[test]
    fn vm_executes_loops_contracts_fields_and_telemetry() {
        let src = r#"
PROGRAMA MonitorTeste

CAMPO contador: INTEIRO <- 0

REGRA_NEGOCIO RegrasMonitor
    EXIGE SISTEMA.cpu() >= 0

    OPERACAO AoIniciar()
    INICIO
        VARIAVEL soma: INTEIRO <- 0
        PARA i DE 1 ATE 4 FACA
            soma <- soma + i
        FIM_PARA
        self.contador <- soma
        VARIAVEL cpu: DECIMAL <- SISTEMA.cpu()
        SE cpu > 10.0 ENTAO
            UI.definir("card_1", "CPU " + TEXTO.formatar_moeda(cpu) + "%")
            UI.definir_numero("prg_1", cpu / 100.0)
        SENAO
            UI.definir("card_1", "Idle")
        FIM_SE
        EXIBA "Soma=" + soma
    FIM
FIM_REGRA_NEGOCIO

FIM_PROGRAMA
"#;
        let mut host = MemoryTestHost::default();
        let mut vm = ThzVm::from_source(src).unwrap();
        vm.init_fields(&mut host);
        vm.call_event(&mut host, "AoIniciar").unwrap();

        assert_eq!(vm.fields.get("contador"), Some(&ThzValue::Int(10)));
        assert_eq!(host.ui_get_text("card_1"), "CPU 23.50%");
        assert!((host.ui_get_number("prg_1") - 0.235).abs() < 1e-6);
        assert_eq!(host.logs, vec!["Soma=10"]);
    }

    #[test]
    fn vm_enforces_exige_contracts() {
        let src = r#"
PROGRAMA TesteContrato

REGRA_NEGOCIO Cadastro
    EXIGE TEXTO.comprimento(UI.ler("txt_nome")) >= 3

    OPERACAO on_btn_1_click()
    INICIO
        UI.definir("sbar_1", "Salvo!")
    FIM
FIM_REGRA_NEGOCIO

FIM_PROGRAMA
"#;
        let mut host = MemoryTestHost::default();
        host.texts.insert("txt_nome".into(), "ab".into());
        let mut vm = ThzVm::from_source(src).unwrap();
        let err = vm.call_event(&mut host, "on_btn_1_click").unwrap_err();
        assert!(err.contains("CONTRATO EXIGE"));
        assert!(host.ui_get_text("sbar_1").is_empty());

        host.texts.insert("txt_nome".into(), "Lucas".into());
        vm.call_event(&mut host, "on_btn_1_click").unwrap();
        assert_eq!(host.ui_get_text("sbar_1"), "Salvo!");
    }

    #[test]
    fn vm_checks_grid_empty_row_count_and_bool() {
        let src = r#"
PROGRAMA TesteUiQueries

REGRA_NEGOCIO Regras
    OPERACAO Verificar()
    INICIO
        SE UI.grade_vazia("grid_1") ENTAO
            UI.definir("sbar_1", "vazia")
        SENAO
            UI.definir("sbar_1", "linhas=" + UI.contar_linhas("grid_1"))
        FIM_SE
        SE UI.ler_booleano("tgl_1") ENTAO
            UI.definir("bdg_1", "ATIVO")
        FIM_SE
    FIM
FIM_REGRA_NEGOCIO

FIM_PROGRAMA
"#;
        let mut host = MemoryTestHost::default();
        let mut vm = ThzVm::from_source(src).unwrap();
        vm.call_event(&mut host, "Verificar").unwrap();
        assert_eq!(host.ui_get_text("sbar_1"), "vazia");
        assert_eq!(host.ui_get_text("bdg_1"), "");

        host.grids.insert("grid_1".into(), 3);
        host.bools.insert("tgl_1".into(), true);
        vm.call_event(&mut host, "Verificar").unwrap();
        assert_eq!(host.ui_get_text("sbar_1"), "linhas=3");
        assert_eq!(host.ui_get_text("bdg_1"), "ATIVO");
    }
}
