//! Nova-inspired data-oriented, `#![forbid(unsafe_code)]` JavaScript runtime.
//!
//! Designed so the entire VM and garbage collector port cleanly to Blood's value semantics:
//! - Every string, object, and function lives in a flat typed `Vec` indexed by a 32-bit handle
//!   (`StrId(u32)`, `ObjId(u32)`, `FnId(u32)`).
//! - `JsValue` has zero raw pointers, zero NaN-boxing `unsafe`, and zero cyclic `Rc<RefCell<_>>`.
//! - Mark-and-sweep GC operates purely over integer handle indices.
//! - Execution is strictly bounded by an instruction fuel budget so scripts cannot hang a tab.

#![forbid(unsafe_code)]

use std::collections::BTreeMap;
use std::fmt;

use vixen_dom::{DomArena, NodeId};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct StrId(pub u32);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ObjId(pub u32);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct FnId(pub u32);

/// Copy value type with zero raw pointers.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum JsValue {
    Undefined,
    Null,
    Bool(bool),
    Number(f64),
    Str(StrId),
    Object(ObjId),
    Function(FnId),
    DomNode(NodeId),
}

impl JsValue {
    pub fn is_truthy(self, heap: &JsHeap) -> bool {
        match self {
            Self::Undefined | Self::Null => false,
            Self::Bool(b) => b,
            Self::Number(n) => n != 0.0 && !n.is_nan(),
            Self::Str(id) => !heap.str(id).is_empty(),
            Self::Object(_) | Self::Function(_) | Self::DomNode(_) => true,
        }
    }

    pub fn to_number(self, heap: &JsHeap) -> f64 {
        match self {
            Self::Undefined => f64::NAN,
            Self::Null | Self::Bool(false) => 0.0,
            Self::Bool(true) => 1.0,
            Self::Number(n) => n,
            Self::Str(id) => heap.str(id).trim().parse::<f64>().unwrap_or(f64::NAN),
            Self::Object(_) | Self::Function(_) | Self::DomNode(_) => f64::NAN,
        }
    }

    pub fn to_display_string(self, heap: &JsHeap) -> String {
        match self {
            Self::Undefined => "undefined".to_owned(),
            Self::Null => "null".to_owned(),
            Self::Bool(b) => b.to_string(),
            Self::Number(n) => {
                if n.fract() == 0.0 && n.abs() < 1e15 {
                    format!("{}", n as i64)
                } else {
                    n.to_string()
                }
            }
            Self::Str(id) => heap.str(id).to_owned(),
            Self::Object(id) => format!("[object #{}]", id.0),
            Self::Function(id) => format!("[function #{}]", id.0),
            Self::DomNode(id) => format!("[DomNode #{}]", id.0),
        }
    }
}

#[derive(Clone, Debug, Default)]
struct JsObject {
    alive: bool,
    props: BTreeMap<String, JsValue>,
}

#[derive(Clone, Debug)]
struct JsFunction {
    params: Vec<String>,
    body: Vec<Stmt>,
}

/// Flat, typed, handle-indexed heap (Nova-style DOD).
#[derive(Clone, Debug, Default)]
pub struct JsHeap {
    strings: Vec<String>,
    objects: Vec<JsObject>,
    functions: Vec<JsFunction>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GcStats {
    pub strings: usize,
    pub live_objects: usize,
    pub reclaimed_objects: usize,
    pub functions: usize,
}

impl JsHeap {
    pub fn alloc_str(&mut self, s: impl Into<String>) -> StrId {
        let s = s.into();
        if let Some(pos) = self.strings.iter().position(|existing| existing == &s) {
            return StrId(pos as u32);
        }
        let id = StrId(self.strings.len() as u32);
        self.strings.push(s);
        id
    }

    pub fn str(&self, id: StrId) -> &str {
        self.strings
            .get(id.0 as usize)
            .map(String::as_str)
            .unwrap_or("")
    }

    pub fn alloc_object(&mut self) -> ObjId {
        if let Some(pos) = self.objects.iter().position(|o| !o.alive) {
            self.objects[pos] = JsObject {
                alive: true,
                props: BTreeMap::new(),
            };
            return ObjId(pos as u32);
        }
        let id = ObjId(self.objects.len() as u32);
        self.objects.push(JsObject {
            alive: true,
            props: BTreeMap::new(),
        });
        id
    }

    pub fn set_prop(&mut self, obj: ObjId, key: impl Into<String>, val: JsValue) {
        if let Some(slot) = self.objects.get_mut(obj.0 as usize)
            && slot.alive
        {
            slot.props.insert(key.into(), val);
        }
    }

    pub fn get_prop(&self, obj: ObjId, key: &str) -> JsValue {
        self.objects
            .get(obj.0 as usize)
            .filter(|slot| slot.alive)
            .and_then(|slot| slot.props.get(key).copied())
            .unwrap_or(JsValue::Undefined)
    }

    fn alloc_fn(&mut self, params: Vec<String>, body: Vec<Stmt>) -> FnId {
        let id = FnId(self.functions.len() as u32);
        self.functions.push(JsFunction { params, body });
        id
    }

    /// Zero-`unsafe` mark-and-sweep collector over `ObjId` handles.
    pub fn collect_garbage(&mut self, roots: &[JsValue]) -> GcStats {
        let mut marked = vec![false; self.objects.len()];
        let mut worklist: Vec<ObjId> = roots
            .iter()
            .filter_map(|v| match *v {
                JsValue::Object(id) => Some(id),
                _ => None,
            })
            .collect();

        while let Some(id) = worklist.pop() {
            let idx = id.0 as usize;
            if idx >= self.objects.len() || marked[idx] || !self.objects[idx].alive {
                continue;
            }
            marked[idx] = true;
            for val in self.objects[idx].props.values() {
                if let JsValue::Object(child) = *val {
                    worklist.push(child);
                }
            }
        }

        let mut live_objects = 0usize;
        let mut reclaimed_objects = 0usize;
        for (idx, obj) in self.objects.iter_mut().enumerate() {
            if obj.alive {
                if marked[idx] {
                    live_objects += 1;
                } else {
                    obj.alive = false;
                    obj.props.clear();
                    reclaimed_objects += 1;
                }
            }
        }

        GcStats {
            strings: self.strings.len(),
            live_objects,
            reclaimed_objects,
            functions: self.functions.len(),
        }
    }

    pub fn stats(&self) -> GcStats {
        GcStats {
            strings: self.strings.len(),
            live_objects: self.objects.iter().filter(|o| o.alive).count(),
            reclaimed_objects: 0,
            functions: self.functions.len(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum JsError {
    Syntax(String),
    Runtime(String),
    FuelExhausted,
}

impl fmt::Display for JsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Syntax(s) => write!(f, "SyntaxError: {s}"),
            Self::Runtime(s) => write!(f, "RuntimeError: {s}"),
            Self::FuelExhausted => write!(f, "RangeError: script exceeded instruction budget"),
        }
    }
}

impl std::error::Error for JsError {}

#[derive(Clone, Debug, Default)]
pub struct JsReport {
    pub last_value: String,
    pub console_logs: Vec<String>,
    pub instructions: usize,
    pub gc_stats: GcStats,
    pub errors: Vec<String>,
}

/// Self-contained handle-based JS VM instance.
#[derive(Clone, Debug)]
pub struct JsVm {
    pub heap: JsHeap,
    scopes: Vec<BTreeMap<String, JsValue>>,
    pub console_logs: Vec<String>,
    pub instructions: usize,
    pub max_instructions: usize,
    document_obj: ObjId,
    console_obj: ObjId,
}

impl Default for JsVm {
    fn default() -> Self {
        Self::new()
    }
}

impl JsVm {
    pub fn new() -> Self {
        let mut heap = JsHeap::default();
        let document_obj = heap.alloc_object();
        let console_obj = heap.alloc_object();
        let mut globals = BTreeMap::new();
        globals.insert("document".to_owned(), JsValue::Object(document_obj));
        globals.insert("console".to_owned(), JsValue::Object(console_obj));
        Self {
            heap,
            scopes: vec![globals],
            console_logs: Vec::new(),
            instructions: 0,
            max_instructions: 100_000,
            document_obj,
            console_obj,
        }
    }

    pub fn eval(&mut self, source: &str, dom: Option<&mut DomArena>) -> Result<JsValue, JsError> {
        let tokens = tokenize(source)?;
        let stmts = Parser::new(tokens).parse_program()?;
        let mut dom_ref = dom;
        let mut last = JsValue::Undefined;
        for stmt in &stmts {
            match self.exec_stmt(stmt, dom_ref.as_deref_mut())? {
                Flow::Value(v) => last = v,
                Flow::Return(v) => return Ok(v),
            }
        }
        Ok(last)
    }

    /// Execute all inline `<script>` tags on a DOM arena and run a clean GC pass.
    pub fn run_document_scripts(&mut self, dom: &mut DomArena) -> JsReport {
        let scripts = dom.inline_scripts();
        let mut last = JsValue::Undefined;
        let mut errors = Vec::new();
        for src in scripts {
            match self.eval(&src, Some(dom)) {
                Ok(v) => last = v,
                Err(e) => errors.push(e.to_string()),
            }
        }
        let mut roots = vec![
            JsValue::Object(self.document_obj),
            JsValue::Object(self.console_obj),
        ];
        for scope in &self.scopes {
            roots.extend(scope.values().copied());
        }
        let gc_stats = self.heap.collect_garbage(&roots);
        JsReport {
            last_value: last.to_display_string(&self.heap),
            console_logs: self.console_logs.clone(),
            instructions: self.instructions,
            gc_stats,
            errors,
        }
    }

    fn tick(&mut self) -> Result<(), JsError> {
        self.instructions += 1;
        if self.instructions > self.max_instructions {
            return Err(JsError::FuelExhausted);
        }
        Ok(())
    }

    fn get_var(&self, name: &str) -> JsValue {
        for scope in self.scopes.iter().rev() {
            if let Some(&v) = scope.get(name) {
                return v;
            }
        }
        JsValue::Undefined
    }

    fn set_var(&mut self, name: &str, val: JsValue) {
        for scope in self.scopes.iter_mut().rev() {
            if scope.contains_key(name) {
                scope.insert(name.to_owned(), val);
                return;
            }
        }
        if let Some(top) = self.scopes.last_mut() {
            top.insert(name.to_owned(), val);
        }
    }

    fn define_var(&mut self, name: String, val: JsValue) {
        if let Some(top) = self.scopes.last_mut() {
            top.insert(name, val);
        }
    }

    fn exec_stmt(&mut self, stmt: &Stmt, mut dom: Option<&mut DomArena>) -> Result<Flow, JsError> {
        self.tick()?;
        match stmt {
            Stmt::VarDecl { name, init } => {
                let val = match init {
                    Some(expr) => self.eval_expr(expr, dom)?,
                    None => JsValue::Undefined,
                };
                self.define_var(name.clone(), val);
                Ok(Flow::Value(JsValue::Undefined))
            }
            Stmt::FnDecl { name, params, body } => {
                let id = self.heap.alloc_fn(params.clone(), body.clone());
                self.define_var(name.clone(), JsValue::Function(id));
                Ok(Flow::Value(JsValue::Undefined))
            }
            Stmt::Return(expr) => {
                let val = match expr {
                    Some(e) => self.eval_expr(e, dom)?,
                    None => JsValue::Undefined,
                };
                Ok(Flow::Return(val))
            }
            Stmt::Block(stmts) => {
                self.scopes.push(BTreeMap::new());
                let mut res = Flow::Value(JsValue::Undefined);
                for s in stmts {
                    res = self.exec_stmt(s, dom.as_deref_mut())?;
                    if matches!(res, Flow::Return(_)) {
                        break;
                    }
                }
                self.scopes.pop();
                Ok(res)
            }
            Stmt::If {
                cond,
                then_branch,
                else_branch,
            } => {
                let c = self.eval_expr(cond, dom.as_deref_mut())?;
                if c.is_truthy(&self.heap) {
                    self.exec_stmt(then_branch, dom)
                } else if let Some(eb) = else_branch {
                    self.exec_stmt(eb, dom)
                } else {
                    Ok(Flow::Value(JsValue::Undefined))
                }
            }
            Stmt::While { cond, body } => {
                let mut last = JsValue::Undefined;
                while self
                    .eval_expr(cond, dom.as_deref_mut())?
                    .is_truthy(&self.heap)
                {
                    match self.exec_stmt(body, dom.as_deref_mut())? {
                        Flow::Value(v) => last = v,
                        Flow::Return(v) => return Ok(Flow::Return(v)),
                    }
                }
                Ok(Flow::Value(last))
            }
            Stmt::Expr(e) => Ok(Flow::Value(self.eval_expr(e, dom)?)),
        }
    }

    fn eval_expr(
        &mut self,
        expr: &Expr,
        mut dom: Option<&mut DomArena>,
    ) -> Result<JsValue, JsError> {
        self.tick()?;
        match expr {
            Expr::Number(n) => Ok(JsValue::Number(*n)),
            Expr::Str(s) => Ok(JsValue::Str(self.heap.alloc_str(s.clone()))),
            Expr::Bool(b) => Ok(JsValue::Bool(*b)),
            Expr::Null => Ok(JsValue::Null),
            Expr::Undefined => Ok(JsValue::Undefined),
            Expr::Ident(name) => Ok(self.get_var(name)),
            Expr::ObjectLit(entries) => {
                let obj = self.heap.alloc_object();
                for (k, v_expr) in entries {
                    let v = self.eval_expr(v_expr, dom.as_deref_mut())?;
                    self.heap.set_prop(obj, k.clone(), v);
                }
                Ok(JsValue::Object(obj))
            }
            Expr::Unary { op, rhs } => {
                let v = self.eval_expr(rhs, dom)?;
                Ok(match op {
                    UnaryOp::Neg => JsValue::Number(-v.to_number(&self.heap)),
                    UnaryOp::Not => JsValue::Bool(!v.is_truthy(&self.heap)),
                })
            }
            Expr::Binary { op, lhs, rhs } => {
                if *op == BinaryOp::And {
                    let lv = self.eval_expr(lhs, dom.as_deref_mut())?;
                    return if !lv.is_truthy(&self.heap) {
                        Ok(lv)
                    } else {
                        self.eval_expr(rhs, dom)
                    };
                }
                if *op == BinaryOp::Or {
                    let lv = self.eval_expr(lhs, dom.as_deref_mut())?;
                    return if lv.is_truthy(&self.heap) {
                        Ok(lv)
                    } else {
                        self.eval_expr(rhs, dom)
                    };
                }
                let l = self.eval_expr(lhs, dom.as_deref_mut())?;
                let r = self.eval_expr(rhs, dom)?;
                Ok(self.eval_binary(*op, l, r))
            }
            Expr::Assign { name, value } => {
                let val = self.eval_expr(value, dom)?;
                self.set_var(name, val);
                Ok(val)
            }
            Expr::Member { object, property } => {
                let obj = self.eval_expr(object, dom.as_deref_mut())?;
                Ok(self.get_member(obj, property, dom.as_deref()))
            }
            Expr::SetMember {
                object,
                property,
                value,
            } => {
                let obj = self.eval_expr(object, dom.as_deref_mut())?;
                let val = self.eval_expr(value, dom.as_deref_mut())?;
                self.set_member(obj, property, val, dom);
                Ok(val)
            }
            Expr::Call { callee, args } => {
                let mut evaluated_args = Vec::with_capacity(args.len());
                for a in args {
                    evaluated_args.push(self.eval_expr(a, dom.as_deref_mut())?);
                }
                if let Expr::Member { object, property } = callee.as_ref() {
                    let target = self.eval_expr(object, dom.as_deref_mut())?;
                    return self.call_method(target, property, &evaluated_args, dom);
                }
                let func = self.eval_expr(callee, dom.as_deref_mut())?;
                match func {
                    JsValue::Function(fn_id) => self.call_fn(fn_id, &evaluated_args, dom),
                    _ => Err(JsError::Runtime(format!(
                        "{} is not a function",
                        func.to_display_string(&self.heap)
                    ))),
                }
            }
        }
    }

    fn eval_binary(&mut self, op: BinaryOp, l: JsValue, r: JsValue) -> JsValue {
        match op {
            BinaryOp::Add => {
                if matches!(l, JsValue::Str(_)) || matches!(r, JsValue::Str(_)) {
                    let s = format!(
                        "{}{}",
                        l.to_display_string(&self.heap),
                        r.to_display_string(&self.heap)
                    );
                    JsValue::Str(self.heap.alloc_str(s))
                } else {
                    JsValue::Number(l.to_number(&self.heap) + r.to_number(&self.heap))
                }
            }
            BinaryOp::Sub => JsValue::Number(l.to_number(&self.heap) - r.to_number(&self.heap)),
            BinaryOp::Mul => JsValue::Number(l.to_number(&self.heap) * r.to_number(&self.heap)),
            BinaryOp::Div => JsValue::Number(l.to_number(&self.heap) / r.to_number(&self.heap)),
            BinaryOp::Rem => JsValue::Number(l.to_number(&self.heap) % r.to_number(&self.heap)),
            BinaryOp::Eq => JsValue::Bool(self.values_equal(l, r)),
            BinaryOp::Ne => JsValue::Bool(!self.values_equal(l, r)),
            BinaryOp::Lt => JsValue::Bool(l.to_number(&self.heap) < r.to_number(&self.heap)),
            BinaryOp::Le => JsValue::Bool(l.to_number(&self.heap) <= r.to_number(&self.heap)),
            BinaryOp::Gt => JsValue::Bool(l.to_number(&self.heap) > r.to_number(&self.heap)),
            BinaryOp::Ge => JsValue::Bool(l.to_number(&self.heap) >= r.to_number(&self.heap)),
            BinaryOp::And | BinaryOp::Or => unreachable!(),
        }
    }

    fn values_equal(&self, l: JsValue, r: JsValue) -> bool {
        match (l, r) {
            (JsValue::Str(a), JsValue::Str(b)) => self.heap.str(a) == self.heap.str(b),
            _ => l == r,
        }
    }

    fn get_member(&mut self, obj: JsValue, prop: &str, dom: Option<&DomArena>) -> JsValue {
        match obj {
            JsValue::Object(id) if id == self.document_obj => {
                if prop == "title"
                    && let Some(d) = dom
                    && let Some(title) = d.title()
                {
                    return JsValue::Str(self.heap.alloc_str(title));
                }
                self.heap.get_prop(id, prop)
            }
            JsValue::Object(id) => self.heap.get_prop(id, prop),
            JsValue::DomNode(nid) => {
                let Some(d) = dom else {
                    return JsValue::Undefined;
                };
                match prop {
                    "textContent" | "innerText" => {
                        let txt = d.text_content(nid);
                        JsValue::Str(self.heap.alloc_str(txt))
                    }
                    "tagName" => d
                        .node(nid)
                        .as_element()
                        .map(|e| JsValue::Str(self.heap.alloc_str(e.tag.to_ascii_uppercase())))
                        .unwrap_or(JsValue::Undefined),
                    "id" => d
                        .node(nid)
                        .as_element()
                        .and_then(|e| e.id())
                        .map(|s| JsValue::Str(self.heap.alloc_str(s.to_owned())))
                        .unwrap_or(JsValue::Str(self.heap.alloc_str(""))),
                    _ => JsValue::Undefined,
                }
            }
            JsValue::Str(sid) if prop == "length" => {
                JsValue::Number(self.heap.str(sid).chars().count() as f64)
            }
            _ => JsValue::Undefined,
        }
    }

    fn set_member(&mut self, obj: JsValue, prop: &str, val: JsValue, dom: Option<&mut DomArena>) {
        match obj {
            JsValue::Object(id) if id == self.document_obj => {
                if prop == "title"
                    && let Some(d) = dom
                    && let Some(title_node) = d.find_first_tag("title")
                {
                    d.set_text_content(title_node, val.to_display_string(&self.heap));
                    return;
                }
                self.heap.set_prop(id, prop.to_owned(), val);
            }
            JsValue::Object(id) => self.heap.set_prop(id, prop.to_owned(), val),
            JsValue::DomNode(nid) => {
                if let Some(d) = dom
                    && (prop == "textContent" || prop == "innerText")
                {
                    d.set_text_content(nid, val.to_display_string(&self.heap));
                }
            }
            _ => {}
        }
    }

    fn call_method(
        &mut self,
        target: JsValue,
        method: &str,
        args: &[JsValue],
        dom: Option<&mut DomArena>,
    ) -> Result<JsValue, JsError> {
        match target {
            JsValue::Object(id) if id == self.console_obj && method == "log" => {
                let line = args
                    .iter()
                    .map(|a| a.to_display_string(&self.heap))
                    .collect::<Vec<_>>()
                    .join(" ");
                self.console_logs.push(line);
                Ok(JsValue::Undefined)
            }
            JsValue::Object(id) if id == self.document_obj => {
                let Some(d) = dom else {
                    return Ok(JsValue::Null);
                };
                let query = args
                    .first()
                    .map(|a| a.to_display_string(&self.heap))
                    .unwrap_or_default();
                let found = match method {
                    "getElementById" => d.get_element_by_id(&query),
                    "querySelector" => d.query_selector(&query),
                    _ => None,
                };
                Ok(found.map(JsValue::DomNode).unwrap_or(JsValue::Null))
            }
            JsValue::DomNode(nid) => {
                let Some(d) = dom else {
                    return Ok(JsValue::Undefined);
                };
                match method {
                    "setAttribute" => {
                        if let (Some(k), Some(v)) = (args.first(), args.get(1)) {
                            let k = k.to_display_string(&self.heap);
                            let v = v.to_display_string(&self.heap);
                            if let Some(el) = d.node_mut(nid).as_element_mut() {
                                el.set_attr(&k, v);
                            }
                        }
                        Ok(JsValue::Undefined)
                    }
                    "getAttribute" => {
                        let k = args
                            .first()
                            .map(|a| a.to_display_string(&self.heap))
                            .unwrap_or_default();
                        let res = d
                            .node(nid)
                            .as_element()
                            .and_then(|el| el.attr(&k))
                            .map(|s| JsValue::Str(self.heap.alloc_str(s.to_owned())))
                            .unwrap_or(JsValue::Null);
                        Ok(res)
                    }
                    _ => Ok(JsValue::Undefined),
                }
            }
            JsValue::Object(id) => {
                if let JsValue::Function(fn_id) = self.heap.get_prop(id, method) {
                    self.call_fn(fn_id, args, dom)
                } else {
                    Err(JsError::Runtime(format!("method `{method}` not found")))
                }
            }
            _ => Err(JsError::Runtime(format!("cannot call `{method}` on value"))),
        }
    }

    fn call_fn(
        &mut self,
        fn_id: FnId,
        args: &[JsValue],
        mut dom: Option<&mut DomArena>,
    ) -> Result<JsValue, JsError> {
        let func = self
            .heap
            .functions
            .get(fn_id.0 as usize)
            .cloned()
            .ok_or_else(|| JsError::Runtime("invalid function handle".to_owned()))?;
        let mut frame = BTreeMap::new();
        for (idx, param) in func.params.iter().enumerate() {
            frame.insert(
                param.clone(),
                args.get(idx).copied().unwrap_or(JsValue::Undefined),
            );
        }
        self.scopes.push(frame);
        let mut ret = JsValue::Undefined;
        for stmt in &func.body {
            if let Flow::Return(v) = self.exec_stmt(stmt, dom.as_deref_mut())? {
                ret = v;
                break;
            }
        }
        self.scopes.pop();
        Ok(ret)
    }
}

enum Flow {
    Value(JsValue),
    Return(JsValue),
}

// --- Lexer & Parser ---

#[derive(Clone, Debug, PartialEq)]
enum Token {
    Number(f64),
    Str(String),
    Ident(String),
    LParen,
    RParen,
    LBrace,
    RBrace,
    Comma,
    Dot,
    Colon,
    Semi,
    Plus,
    Minus,
    Star,
    Slash,
    Percent,
    Bang,
    Assign,
    EqEq,
    BangEq,
    Lt,
    Le,
    Gt,
    Ge,
    AndAnd,
    OrOr,
    Eof,
}

fn tokenize(src: &str) -> Result<Vec<Token>, JsError> {
    let mut tokens = Vec::new();
    let bytes = src.as_bytes();
    let mut i = 0;

    while i < bytes.len() {
        let b = bytes[i];
        if b.is_ascii_whitespace() {
            i += 1;
            continue;
        }
        if b == b'/' && bytes.get(i + 1) == Some(&b'/') {
            while i < bytes.len() && bytes[i] != b'\n' {
                i += 1;
            }
            continue;
        }
        if b == b'/' && bytes.get(i + 1) == Some(&b'*') {
            i += 2;
            while i + 1 < bytes.len() && !(bytes[i] == b'*' && bytes[i + 1] == b'/') {
                i += 1;
            }
            i = (i + 2).min(bytes.len());
            continue;
        }
        if b == b'"' || b == b'\'' || b == b'`' {
            let q = b;
            i += 1;
            let mut out = String::new();
            while i < bytes.len() && bytes[i] != q {
                if bytes[i] == b'\\' && i + 1 < bytes.len() {
                    i += 1;
                    match bytes[i] {
                        b'n' => out.push('\n'),
                        b't' => out.push('\t'),
                        b'r' => out.push('\r'),
                        other => out.push(other as char),
                    }
                    i += 1;
                } else {
                    let ch = src[i..].chars().next().unwrap();
                    out.push(ch);
                    i += ch.len_utf8();
                }
            }
            if i >= bytes.len() {
                return Err(JsError::Syntax("unterminated string".to_owned()));
            }
            i += 1;
            tokens.push(Token::Str(out));
            continue;
        }
        if b.is_ascii_digit() {
            let s = i;
            while i < bytes.len() && (bytes[i].is_ascii_digit() || bytes[i] == b'.') {
                i += 1;
            }
            let n = src[s..i]
                .parse::<f64>()
                .map_err(|_| JsError::Syntax(format!("invalid number `{}`", &src[s..i])))?;
            tokens.push(Token::Number(n));
            continue;
        }
        if b.is_ascii_alphabetic() || b == b'_' || b == b'$' {
            let s = i;
            while i < bytes.len()
                && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_' || bytes[i] == b'$')
            {
                i += 1;
            }
            tokens.push(Token::Ident(src[s..i].to_owned()));
            continue;
        }

        let two = src.get(i..i + 2).unwrap_or("");
        let three = src.get(i..i + 3).unwrap_or("");
        if three == "===" {
            tokens.push(Token::EqEq);
            i += 3;
            continue;
        }
        if three == "!==" {
            tokens.push(Token::BangEq);
            i += 3;
            continue;
        }
        match two {
            "==" => {
                tokens.push(Token::EqEq);
                i += 2;
                continue;
            }
            "!=" => {
                tokens.push(Token::BangEq);
                i += 2;
                continue;
            }
            "<=" => {
                tokens.push(Token::Le);
                i += 2;
                continue;
            }
            ">=" => {
                tokens.push(Token::Ge);
                i += 2;
                continue;
            }
            "&&" => {
                tokens.push(Token::AndAnd);
                i += 2;
                continue;
            }
            "||" => {
                tokens.push(Token::OrOr);
                i += 2;
                continue;
            }
            _ => {}
        }

        let single = match b {
            b'(' => Token::LParen,
            b')' => Token::RParen,
            b'{' => Token::LBrace,
            b'}' => Token::RBrace,
            b',' => Token::Comma,
            b'.' => Token::Dot,
            b':' => Token::Colon,
            b';' => Token::Semi,
            b'+' => Token::Plus,
            b'-' => Token::Minus,
            b'*' => Token::Star,
            b'/' => Token::Slash,
            b'%' => Token::Percent,
            b'!' => Token::Bang,
            b'=' => Token::Assign,
            b'<' => Token::Lt,
            b'>' => Token::Gt,
            other => {
                return Err(JsError::Syntax(format!(
                    "unexpected char `{}`",
                    other as char
                )));
            }
        };
        tokens.push(single);
        i += 1;
    }

    tokens.push(Token::Eof);
    Ok(tokens)
}

#[derive(Clone, Debug)]
enum Stmt {
    VarDecl {
        name: String,
        init: Option<Expr>,
    },
    FnDecl {
        name: String,
        params: Vec<String>,
        body: Vec<Stmt>,
    },
    Return(Option<Expr>),
    Block(Vec<Stmt>),
    If {
        cond: Expr,
        then_branch: Box<Stmt>,
        else_branch: Option<Box<Stmt>>,
    },
    While {
        cond: Expr,
        body: Box<Stmt>,
    },
    Expr(Expr),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum UnaryOp {
    Neg,
    Not,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BinaryOp {
    Add,
    Sub,
    Mul,
    Div,
    Rem,
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    And,
    Or,
}

#[derive(Clone, Debug)]
enum Expr {
    Number(f64),
    Str(String),
    Bool(bool),
    Null,
    Undefined,
    Ident(String),
    ObjectLit(Vec<(String, Expr)>),
    Unary {
        op: UnaryOp,
        rhs: Box<Expr>,
    },
    Binary {
        op: BinaryOp,
        lhs: Box<Expr>,
        rhs: Box<Expr>,
    },
    Assign {
        name: String,
        value: Box<Expr>,
    },
    Member {
        object: Box<Expr>,
        property: String,
    },
    SetMember {
        object: Box<Expr>,
        property: String,
        value: Box<Expr>,
    },
    Call {
        callee: Box<Expr>,
        args: Vec<Expr>,
    },
}

struct Parser {
    tokens: Vec<Token>,
    pos: usize,
}

impl Parser {
    fn new(tokens: Vec<Token>) -> Self {
        Self { tokens, pos: 0 }
    }

    fn peek(&self) -> &Token {
        self.tokens.get(self.pos).unwrap_or(&Token::Eof)
    }

    fn bump(&mut self) -> Token {
        let t = self.peek().clone();
        if self.pos < self.tokens.len() {
            self.pos += 1;
        }
        t
    }

    fn eat_semi(&mut self) {
        if *self.peek() == Token::Semi {
            self.bump();
        }
    }

    fn expect(&mut self, wanted: Token) -> Result<(), JsError> {
        let got = self.bump();
        if got == wanted {
            Ok(())
        } else {
            Err(JsError::Syntax(format!("expected {wanted:?}, got {got:?}")))
        }
    }

    fn parse_program(&mut self) -> Result<Vec<Stmt>, JsError> {
        let mut stmts = Vec::new();
        while *self.peek() != Token::Eof {
            if *self.peek() == Token::Semi {
                self.bump();
                continue;
            }
            stmts.push(self.parse_stmt()?);
        }
        Ok(stmts)
    }

    fn parse_stmt(&mut self) -> Result<Stmt, JsError> {
        match self.peek() {
            Token::Ident(kw) if kw == "let" || kw == "const" || kw == "var" => {
                self.bump();
                let Token::Ident(name) = self.bump() else {
                    return Err(JsError::Syntax("expected variable name".to_owned()));
                };
                let init = if *self.peek() == Token::Assign {
                    self.bump();
                    Some(self.parse_expr()?)
                } else {
                    None
                };
                self.eat_semi();
                Ok(Stmt::VarDecl { name, init })
            }
            Token::Ident(kw) if kw == "function" => {
                self.bump();
                let Token::Ident(name) = self.bump() else {
                    return Err(JsError::Syntax("expected function name".to_owned()));
                };
                self.expect(Token::LParen)?;
                let mut params = Vec::new();
                while *self.peek() != Token::RParen && *self.peek() != Token::Eof {
                    let Token::Ident(p) = self.bump() else {
                        return Err(JsError::Syntax("expected parameter name".to_owned()));
                    };
                    params.push(p);
                    if *self.peek() == Token::Comma {
                        self.bump();
                    }
                }
                self.expect(Token::RParen)?;
                let Stmt::Block(body) = self.parse_block()? else {
                    unreachable!()
                };
                Ok(Stmt::FnDecl { name, params, body })
            }
            Token::Ident(kw) if kw == "return" => {
                self.bump();
                let expr = if matches!(self.peek(), Token::Semi | Token::RBrace | Token::Eof) {
                    None
                } else {
                    Some(self.parse_expr()?)
                };
                self.eat_semi();
                Ok(Stmt::Return(expr))
            }
            Token::Ident(kw) if kw == "if" => {
                self.bump();
                self.expect(Token::LParen)?;
                let cond = self.parse_expr()?;
                self.expect(Token::RParen)?;
                let then_branch = Box::new(self.parse_stmt()?);
                let else_branch = if matches!(self.peek(), Token::Ident(k) if k == "else") {
                    self.bump();
                    Some(Box::new(self.parse_stmt()?))
                } else {
                    None
                };
                Ok(Stmt::If {
                    cond,
                    then_branch,
                    else_branch,
                })
            }
            Token::Ident(kw) if kw == "while" => {
                self.bump();
                self.expect(Token::LParen)?;
                let cond = self.parse_expr()?;
                self.expect(Token::RParen)?;
                let body = Box::new(self.parse_stmt()?);
                Ok(Stmt::While { cond, body })
            }
            Token::LBrace => self.parse_block(),
            _ => {
                let expr = self.parse_expr()?;
                self.eat_semi();
                Ok(Stmt::Expr(expr))
            }
        }
    }

    fn parse_block(&mut self) -> Result<Stmt, JsError> {
        self.expect(Token::LBrace)?;
        let mut stmts = Vec::new();
        while *self.peek() != Token::RBrace && *self.peek() != Token::Eof {
            if *self.peek() == Token::Semi {
                self.bump();
                continue;
            }
            stmts.push(self.parse_stmt()?);
        }
        self.expect(Token::RBrace)?;
        Ok(Stmt::Block(stmts))
    }

    fn parse_expr(&mut self) -> Result<Expr, JsError> {
        let lhs = self.parse_or()?;
        if *self.peek() == Token::Assign {
            self.bump();
            let val = self.parse_expr()?;
            return match lhs {
                Expr::Ident(name) => Ok(Expr::Assign {
                    name,
                    value: Box::new(val),
                }),
                Expr::Member { object, property } => Ok(Expr::SetMember {
                    object,
                    property,
                    value: Box::new(val),
                }),
                _ => Err(JsError::Syntax("invalid assignment target".to_owned())),
            };
        }
        Ok(lhs)
    }

    fn parse_or(&mut self) -> Result<Expr, JsError> {
        let mut expr = self.parse_and()?;
        while *self.peek() == Token::OrOr {
            self.bump();
            let rhs = self.parse_and()?;
            expr = Expr::Binary {
                op: BinaryOp::Or,
                lhs: Box::new(expr),
                rhs: Box::new(rhs),
            };
        }
        Ok(expr)
    }

    fn parse_and(&mut self) -> Result<Expr, JsError> {
        let mut expr = self.parse_eq()?;
        while *self.peek() == Token::AndAnd {
            self.bump();
            let rhs = self.parse_eq()?;
            expr = Expr::Binary {
                op: BinaryOp::And,
                lhs: Box::new(expr),
                rhs: Box::new(rhs),
            };
        }
        Ok(expr)
    }

    fn parse_eq(&mut self) -> Result<Expr, JsError> {
        let mut expr = self.parse_cmp()?;
        loop {
            let op = match self.peek() {
                Token::EqEq => BinaryOp::Eq,
                Token::BangEq => BinaryOp::Ne,
                _ => break,
            };
            self.bump();
            let rhs = self.parse_cmp()?;
            expr = Expr::Binary {
                op,
                lhs: Box::new(expr),
                rhs: Box::new(rhs),
            };
        }
        Ok(expr)
    }

    fn parse_cmp(&mut self) -> Result<Expr, JsError> {
        let mut expr = self.parse_add()?;
        loop {
            let op = match self.peek() {
                Token::Lt => BinaryOp::Lt,
                Token::Le => BinaryOp::Le,
                Token::Gt => BinaryOp::Gt,
                Token::Ge => BinaryOp::Ge,
                _ => break,
            };
            self.bump();
            let rhs = self.parse_add()?;
            expr = Expr::Binary {
                op,
                lhs: Box::new(expr),
                rhs: Box::new(rhs),
            };
        }
        Ok(expr)
    }

    fn parse_add(&mut self) -> Result<Expr, JsError> {
        let mut expr = self.parse_mul()?;
        loop {
            let op = match self.peek() {
                Token::Plus => BinaryOp::Add,
                Token::Minus => BinaryOp::Sub,
                _ => break,
            };
            self.bump();
            let rhs = self.parse_mul()?;
            expr = Expr::Binary {
                op,
                lhs: Box::new(expr),
                rhs: Box::new(rhs),
            };
        }
        Ok(expr)
    }

    fn parse_mul(&mut self) -> Result<Expr, JsError> {
        let mut expr = self.parse_unary()?;
        loop {
            let op = match self.peek() {
                Token::Star => BinaryOp::Mul,
                Token::Slash => BinaryOp::Div,
                Token::Percent => BinaryOp::Rem,
                _ => break,
            };
            self.bump();
            let rhs = self.parse_unary()?;
            expr = Expr::Binary {
                op,
                lhs: Box::new(expr),
                rhs: Box::new(rhs),
            };
        }
        Ok(expr)
    }

    fn parse_unary(&mut self) -> Result<Expr, JsError> {
        match self.peek() {
            Token::Minus => {
                self.bump();
                Ok(Expr::Unary {
                    op: UnaryOp::Neg,
                    rhs: Box::new(self.parse_unary()?),
                })
            }
            Token::Bang => {
                self.bump();
                Ok(Expr::Unary {
                    op: UnaryOp::Not,
                    rhs: Box::new(self.parse_unary()?),
                })
            }
            _ => self.parse_postfix(),
        }
    }

    fn parse_postfix(&mut self) -> Result<Expr, JsError> {
        let mut expr = self.parse_primary()?;
        loop {
            match self.peek() {
                Token::Dot => {
                    self.bump();
                    let Token::Ident(property) = self.bump() else {
                        return Err(JsError::Syntax("expected property name".to_owned()));
                    };
                    expr = Expr::Member {
                        object: Box::new(expr),
                        property,
                    };
                }
                Token::LParen => {
                    self.bump();
                    let mut args = Vec::new();
                    while *self.peek() != Token::RParen && *self.peek() != Token::Eof {
                        args.push(self.parse_expr()?);
                        if *self.peek() == Token::Comma {
                            self.bump();
                        }
                    }
                    self.expect(Token::RParen)?;
                    expr = Expr::Call {
                        callee: Box::new(expr),
                        args,
                    };
                }
                _ => break,
            }
        }
        Ok(expr)
    }

    fn parse_primary(&mut self) -> Result<Expr, JsError> {
        match self.bump() {
            Token::Number(n) => Ok(Expr::Number(n)),
            Token::Str(s) => Ok(Expr::Str(s)),
            Token::Ident(s) => match s.as_str() {
                "true" => Ok(Expr::Bool(true)),
                "false" => Ok(Expr::Bool(false)),
                "null" => Ok(Expr::Null),
                "undefined" => Ok(Expr::Undefined),
                _ => Ok(Expr::Ident(s)),
            },
            Token::LParen => {
                let inner = self.parse_expr()?;
                self.expect(Token::RParen)?;
                Ok(inner)
            }
            Token::LBrace => {
                let mut entries = Vec::new();
                while *self.peek() != Token::RBrace && *self.peek() != Token::Eof {
                    let key = match self.bump() {
                        Token::Ident(k) | Token::Str(k) => k,
                        other => {
                            return Err(JsError::Syntax(format!(
                                "expected object key, got {other:?}"
                            )));
                        }
                    };
                    self.expect(Token::Colon)?;
                    let val = self.parse_expr()?;
                    entries.push((key, val));
                    if *self.peek() == Token::Comma {
                        self.bump();
                    }
                }
                self.expect(Token::RBrace)?;
                Ok(Expr::ObjectLit(entries))
            }
            other => Err(JsError::Syntax(format!("unexpected token {other:?}"))),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use vixen_dom::parse_html;

    #[test]
    fn mutates_arena_dom_and_collects_unreachable_handle_objects() {
        let mut dom = parse_html(
            r#"<html><head><title>Before</title></head><body>
                <p id="status">Initial</p>
                <script>
                    function bump(n) { return n + 1; }
                    let garbage = { a: 1, b: 2 };
                    garbage = null;
                    let target = document.getElementById("status");
                    target.textContent = "Updated #" + bump(41);
                    document.title = "After";
                    console.log("done", target.textContent);
                </script>
            </body></html>"#,
        );

        let mut vm = JsVm::new();
        let report = vm.run_document_scripts(&mut dom);
        assert!(report.errors.is_empty(), "errors: {:?}", report.errors);
        assert_eq!(dom.title().as_deref(), Some("After"));
        let status = dom.get_element_by_id("status").unwrap();
        assert_eq!(dom.text_content(status), "Updated #42");
        assert_eq!(report.console_logs, vec!["done Updated #42"]);
        assert_eq!(report.gc_stats.reclaimed_objects, 1);
    }
}
