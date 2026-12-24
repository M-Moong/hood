//! 실습용 최소 SQL 해석기. 진짜 SQL 엔진이 아니라 아래 문법만 이해하는 작은 해석기다.
//!
//! ```text
//! 문장 := SELECT문 (UNION SELECT문)* [;]
//! SELECT문 := SELECT (* | 값, 값…) [FROM 표] [WHERE 조건]
//! 조건 := 조건 OR 조건 | 조건 AND 조건 | ( 조건 ) | 값 (= | != | <> | < | > | <= | >= | LIKE) 값
//! 값   := 열 이름 | '문자열'('' 로 따옴표) | 정수 | ?(바인딩 자리)
//! ```
//!
//! `--` 뒤는 주석이다. 그 밖의 SQL(DROP, 여러 문장 등)은 한국어 안내로 거절한다.
//! 값은 글자로 비교한다(`1 = '1'`은 참). 크기 비교는 양쪽이 정수면 수로 한다.
//! `sqlite_master` 표는 (name, sql)로 표 목록을 돌려준다. 데이터는 읽기만 한다.

/// 해석·실행 오류. 사용자에게 그대로 보여 줄 한국어 문장이다.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SqlError(pub String);

/// 진짜 SQLite의 영어 원문과 우리말 안내가 함께 있는 오류의 구분 글자.
const NOTE: &str = "\n  → ";

impl SqlError {
    pub(crate) fn real(english: impl std::fmt::Display, korean: impl std::fmt::Display) -> Self {
        Self(format!("{english}{NOTE}{korean}"))
    }

    /// `sqlite3`가 영어 원문 앞에 붙이는 말.
    pub(crate) fn stage(&self) -> &'static str {
        if self.0.contains(NOTE) {
            "in prepare, "
        } else {
            ""
        }
    }

    /// 웹 서버 응답의 오류 줄.
    pub(crate) fn page(&self) -> String {
        let head = if self.0.contains(NOTE) {
            "SQL error"
        } else {
            "SQL 오류"
        };
        format!("{head}: {}\n", self.0)
    }
}

fn fail<T>(msg: impl Into<String>) -> Result<T, SqlError> {
    Err(SqlError(msg.into()))
}

/// SQL 글자 수 상한(토큰). 넘으면 거절한다.
const MAX_TOKENS: usize = 200;
/// 한 번에 돌려주는 행 수 상한.
pub const MAX_ROWS: usize = 50;

/// 실습 해석기의 한계를 알리는 말. 오류를 숨기는 서버도 이 안내는 보여 준다.
pub(crate) const OUT_OF_LAB: &str = "이 실습에서 다루지 않";

/// 실습에서 "다루지 않는" 것으로 안내할 SQL 낱말.
const OUT_OF_SCOPE: &[&str] = &[
    "insert", "update", "delete", "drop", "create", "alter", "truncate", "limit", "order", "group",
    "having", "join", "all", "not", "in", "is", "between", "exists", "case", "exec", "sleep",
    "into", "set", "as", "distinct", "offset", "with", "null", "declare",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Op {
    Eq,
    Ne,
    Lt,
    Gt,
    Le,
    Ge,
    Like,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Tok {
    Ident(String),
    Str(String),
    Int(String),
    Star,
    Comma,
    LParen,
    RParen,
    Op(Op),
    Param,
    Semi,
}

fn show(t: &Tok) -> String {
    match t {
        Tok::Ident(s) | Tok::Int(s) => s.clone(),
        Tok::Str(s) => format!("'{s}'"),
        Tok::Star => "*".into(),
        Tok::Comma => ",".into(),
        Tok::LParen => "(".into(),
        Tok::RParen => ")".into(),
        Tok::Op(op) => match op {
            Op::Eq => "=",
            Op::Ne => "!=",
            Op::Lt => "<",
            Op::Gt => ">",
            Op::Le => "<=",
            Op::Ge => ">=",
            Op::Like => "LIKE",
        }
        .into(),
        Tok::Param => "?".into(),
        Tok::Semi => ";".into(),
    }
}

pub(crate) fn lex(sql: &str) -> Result<Vec<Tok>, SqlError> {
    let mut out = Vec::new();
    let mut it = sql.chars().peekable();
    while let Some(&c) = it.peek() {
        if out.len() > MAX_TOKENS {
            return fail("SQL이 너무 길어요. 이 실습은 짧은 조건만 해석해요.");
        }
        match c {
            c if c.is_whitespace() => {
                it.next();
            }
            '-' => {
                it.next();
                if it.next() != Some('-') {
                    return fail("`-` 기호는 해석할 수 없어요. 주석은 `--` 두 개로 써요.");
                }
                break; // `--` 뒤는 줄 끝까지 주석
            }
            '\'' => {
                it.next();
                let mut s = String::new();
                loop {
                    match it.next() {
                        None => {
                            // SQLite는 앞에서 닫힌 글자 바로 뒤의 낱말을 먼저 탓한다(`'it's'`의 `s`).
                            let english = match out.as_slice() {
                                [.., Tok::Str(_), Tok::Ident(word)]
                                    if !["and", "or", "union", "like"]
                                        .contains(&word.to_ascii_lowercase().as_str()) =>
                                {
                                    format!("near \"{word}\": syntax error")
                                }
                                _ => format!("unrecognized token: \"'{}\"", s.replace('\'', "''")),
                            };
                            return Err(SqlError::real(
                                english,
                                "문법 오류: 문자열의 따옴표(')가 닫히지 않았어요.",
                            ));
                        }
                        Some('\'') if it.peek() == Some(&'\'') => {
                            it.next();
                            s.push('\'');
                        }
                        Some('\'') => break,
                        Some(c) => s.push(c),
                    }
                }
                out.push(Tok::Str(s));
            }
            '0'..='9' => {
                let mut n = String::new();
                while let Some(d) = it.next_if(char::is_ascii_digit) {
                    n.push(d);
                }
                if it.peek().is_some_and(|c| c.is_alphanumeric() || *c == '_') {
                    return fail(format!("문법 오류: `{n}` 뒤에 글자가 붙어 있어요."));
                }
                out.push(Tok::Int(n));
            }
            c if c.is_ascii_alphabetic() || c == '_' => {
                let mut id = String::new();
                while let Some(d) = it.next_if(|c| c.is_ascii_alphanumeric() || *c == '_') {
                    id.push(d);
                }
                out.push(Tok::Ident(id));
            }
            '*' | ',' | '(' | ')' | '=' | '?' | ';' => {
                it.next();
                out.push(match c {
                    '*' => Tok::Star,
                    ',' => Tok::Comma,
                    '(' => Tok::LParen,
                    ')' => Tok::RParen,
                    '=' => Tok::Op(Op::Eq),
                    '?' => Tok::Param,
                    _ => Tok::Semi,
                });
            }
            '!' | '<' | '>' => {
                it.next();
                let op = match (c, it.next_if(|n| *n == '=' || (c == '<' && *n == '>'))) {
                    ('!', Some('=')) | ('<', Some('>')) => Op::Ne,
                    ('<', Some('=')) => Op::Le,
                    ('<', None) => Op::Lt,
                    ('>', Some('=')) => Op::Ge,
                    ('>', None) => Op::Gt,
                    _ => return fail("`!` 뒤에는 `=`가 와야 해요. 다르다는 `!=`예요."),
                };
                out.push(Tok::Op(op));
            }
            '"' => {
                return fail(
                    "글자 값은 작은따옴표로 적어요: 'seoul'. 큰따옴표는 SQL 문장 전체를 감쌀 때만 써요.",
                );
            }
            '/' | '#' => {
                return fail(format!(
                    "`{c}` 주석은 이 실습에서 다루지 않아요. 주석은 `--`만 해석해요."
                ));
            }
            c => {
                return fail(format!(
                    "`{c}` 기호는 이 실습의 SQL 해석기가 다루지 않아요."
                ));
            }
        }
    }
    Ok(out)
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Operand {
    Column(String),
    Lit(String),
    Param(usize),
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Expr {
    Or(Box<Expr>, Box<Expr>),
    And(Box<Expr>, Box<Expr>),
    Cmp(Operand, Op, Operand),
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Part {
    /// `*`이면 비어 있다.
    columns: Vec<Operand>,
    /// `SELECT 1, 2`처럼 표 없이 물으면 없다.
    table: Option<String>,
    filter: Option<Expr>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Select {
    /// `UNION`으로 이어진 SELECT들. 하나 이상이다.
    parts: Vec<Part>,
    params: usize,
}

struct Parser {
    toks: Vec<Tok>,
    pos: usize,
    params: usize,
}

impl Parser {
    fn peek(&self) -> Option<&Tok> {
        self.toks.get(self.pos)
    }

    fn bump(&mut self) -> Option<Tok> {
        let t = self.toks.get(self.pos).cloned();
        self.pos += 1;
        t
    }

    fn kw(&mut self, word: &str) -> bool {
        let hit = matches!(self.peek(), Some(Tok::Ident(s)) if s.eq_ignore_ascii_case(word));
        if hit {
            self.pos += 1;
        }
        hit
    }

    fn unexpected<T>(&self, expected: &str) -> Result<T, SqlError> {
        match self.toks.get(self.pos) {
            Some(Tok::Ident(w)) if OUT_OF_SCOPE.contains(&w.to_ascii_lowercase().as_str()) => {
                fail(format!(
                    "`{w}`는 이 실습에서 다루지 않는 SQL이에요. 여기서는 SELECT ... FROM ... WHERE, AND/OR, LIKE, UNION만 해석해요."
                ))
            }
            Some(t) => fail(format!(
                "문법 오류: `{}` 근처에서 {expected}이(가) 필요해요.",
                show(t)
            )),
            None => fail(format!(
                "문법 오류: SQL이 끝났는데 {expected}이(가) 필요해요."
            )),
        }
    }

    fn ident(&mut self, what: &str) -> Result<String, SqlError> {
        match self.peek() {
            Some(Tok::Ident(s))
                if !OUT_OF_SCOPE.contains(&s.to_ascii_lowercase().as_str())
                    && !["select", "from", "where", "and", "or", "union", "like"]
                        .contains(&s.to_ascii_lowercase().as_str()) =>
            {
                let s = s.to_ascii_lowercase();
                self.pos += 1;
                Ok(s)
            }
            _ => self.unexpected(what),
        }
    }

    fn query(&mut self) -> Result<Select, SqlError> {
        let mut parts = vec![self.part()?];
        while self.kw("union") {
            parts.push(self.part()?);
        }
        let ended = self.peek() == Some(&Tok::Semi);
        if ended {
            self.pos += 1;
        }
        if self.pos < self.toks.len() {
            return if ended {
                fail("한 번에 한 문장만 실행할 수 있어요. `;` 뒤에 다른 SQL을 이을 수 없어요.")
            } else {
                self.unexpected("문장의 끝")
            };
        }
        Ok(Select {
            parts,
            params: self.params,
        })
    }

    fn part(&mut self) -> Result<Part, SqlError> {
        if !self.kw("select") {
            return self.unexpected("SELECT");
        }
        let mut columns = Vec::new();
        if self.peek() == Some(&Tok::Star) {
            self.pos += 1;
        } else {
            loop {
                columns.push(self.operand()?);
                if self.peek() == Some(&Tok::Comma) {
                    self.pos += 1;
                } else {
                    break;
                }
            }
        }
        let table = if self.kw("from") {
            Some(self.ident("표 이름")?)
        } else if columns.is_empty() || columns.iter().any(|c| matches!(c, Operand::Column(_))) {
            return self.unexpected("FROM");
        } else {
            None
        };
        let filter = if self.kw("where") {
            Some(self.or()?)
        } else {
            None
        };
        Ok(Part {
            columns,
            table,
            filter,
        })
    }

    fn or(&mut self) -> Result<Expr, SqlError> {
        let mut left = self.and()?;
        while self.kw("or") {
            left = Expr::Or(Box::new(left), Box::new(self.and()?));
        }
        Ok(left)
    }

    fn and(&mut self) -> Result<Expr, SqlError> {
        let mut left = self.primary()?;
        while self.kw("and") {
            left = Expr::And(Box::new(left), Box::new(self.primary()?));
        }
        Ok(left)
    }

    fn primary(&mut self) -> Result<Expr, SqlError> {
        if self.peek() == Some(&Tok::LParen) {
            self.pos += 1;
            let e = self.or()?;
            if self.bump() != Some(Tok::RParen) {
                self.pos -= 1;
                return self.unexpected("닫는 괄호 `)`");
            }
            return Ok(e);
        }
        let left = self.operand()?;
        let op = match self.peek() {
            Some(Tok::Op(op)) => *op,
            Some(Tok::Ident(w)) if w.eq_ignore_ascii_case("like") => Op::Like,
            _ => return self.unexpected("비교 연산자(=, !=, <, >, LIKE)"),
        };
        self.pos += 1;
        Ok(Expr::Cmp(left, op, self.operand()?))
    }

    fn operand(&mut self) -> Result<Operand, SqlError> {
        match self.peek() {
            Some(Tok::Str(s) | Tok::Int(s)) => {
                let s = s.clone();
                self.pos += 1;
                Ok(Operand::Lit(s))
            }
            Some(Tok::Param) => {
                self.pos += 1;
                self.params += 1;
                Ok(Operand::Param(self.params - 1))
            }
            _ => {
                let name = self.ident("열 이름이나 값")?;
                if self.peek() == Some(&Tok::LParen) {
                    return fail(format!(
                        "`{name}(…)` 같은 함수는 {OUT_OF_LAB}아요. =, <, >, LIKE로 견줘 보세요."
                    ));
                }
                Ok(Operand::Column(name))
            }
        }
    }
}

/// 실행 결과: 열 이름과 행(최대 [`MAX_ROWS`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rows {
    pub columns: Vec<String>,
    pub rows: Vec<Vec<String>>,
    /// 조건에 맞는 행이 상한보다 많아 잘랐다.
    pub truncated: bool,
}

/// 메모리 표. 읽기만 한다. 모든 값은 글자다(`"5000"`).
#[derive(Debug, Clone, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Table {
    pub name: String,
    pub columns: Vec<String>,
    pub rows: Vec<Vec<String>>,
}

impl Select {
    /// SQL 글을 해석한다. 문법을 벗어나면 한국어 안내 오류.
    pub fn parse(sql: &str) -> Result<Self, SqlError> {
        let toks = lex(sql)?;
        Parser {
            toks,
            pos: 0,
            params: 0,
        }
        .query()
    }

    /// 바인딩 자리(`?`) 수.
    pub fn params(&self) -> usize {
        self.params
    }

    /// 표들에서 실행한다. `params`는 `?`에 순서대로 들어갈 값이다(값으로만 쓰이고 SQL로 해석되지 않는다).
    pub fn run(&self, tables: &[Table], params: &[String]) -> Result<Rows, SqlError> {
        if params.len() != self.params {
            return fail(format!(
                "바인딩 값이 {}개 필요한데 {}개를 받았어요.",
                self.params,
                params.len()
            ));
        }
        let mut all: Option<Rows> = None;
        for part in &self.parts {
            let next = part.run(tables, params)?;
            let Some(rows) = &mut all else {
                all = Some(next);
                continue;
            };
            if rows.columns.len() != next.columns.len() {
                return Err(SqlError::real(
                    "SELECTs to the left and right of UNION do not have the same number of result columns",
                    format!(
                        "UNION 앞뒤의 열 개수가 달라요. (앞 {}개, 뒤 {}개)",
                        rows.columns.len(),
                        next.columns.len()
                    ),
                ));
            }
            rows.truncated |= next.truncated;
            for row in next.rows {
                if rows.rows.len() == MAX_ROWS {
                    rows.truncated = true;
                    break;
                }
                rows.rows.push(row);
            }
        }
        let mut rows = all.expect("해석기는 SELECT를 하나 이상 만든다");
        // UNION은 겹치는 줄을 한 번만 돌려준다.
        if self.parts.len() > 1 {
            let mut seen = std::collections::HashSet::new();
            rows.rows.retain(|r| seen.insert(r.clone()));
        }
        Ok(rows)
    }
}

pub(crate) fn catalog(tables: &[Table]) -> Table {
    Table {
        name: "sqlite_master".into(),
        columns: vec!["name".into(), "sql".into(), "type".into()],
        rows: tables
            .iter()
            .map(|t| {
                let sql = format!("CREATE TABLE {} ({})", t.name, t.columns.join(", "));
                vec![t.name.clone(), sql, "table".into()]
            })
            .collect(),
    }
}

impl Part {
    fn run(&self, tables: &[Table], params: &[String]) -> Result<Rows, SqlError> {
        let catalog = catalog(tables);
        // 표 없이 물으면 열 없는 한 줄짜리 표로 본다.
        let none = Table {
            name: String::new(),
            columns: Vec::new(),
            rows: vec![Vec::new()],
        };
        let table = match &self.table {
            None => &none,
            Some(name) if *name == catalog.name => &catalog,
            Some(name) => tables.iter().find(|t| t.name == *name).ok_or_else(|| {
                SqlError::real(
                    format!("no such table: {name}"),
                    format!("`{name}` 표가 없어요."),
                )
            })?,
        };
        let col = |name: &str| {
            table.columns.iter().position(|c| c == name).ok_or_else(|| {
                SqlError::real(
                    format!("no such column: {name}"),
                    format!("`{name}` 열이 없어요."),
                )
            })
        };
        let picked: Vec<Operand> = if self.columns.is_empty() {
            let shown = match &self.table {
                Some(name) if *name == catalog.name => 2,
                _ => table.columns.len(),
            };
            table.columns[..shown]
                .iter()
                .cloned()
                .map(Operand::Column)
                .collect()
        } else {
            self.columns.clone()
        };
        for o in &picked {
            if let Operand::Column(c) = o {
                col(c)?;
            }
        }
        if let Some(f) = &self.filter {
            check_columns(f, &col)?;
        }
        let mut rows = Vec::new();
        let mut truncated = false;
        for row in &table.rows {
            if self
                .filter
                .as_ref()
                .is_none_or(|f| eval(f, table, row, params))
            {
                if rows.len() == MAX_ROWS {
                    truncated = true;
                    break;
                }
                rows.push(
                    picked
                        .iter()
                        .map(|o| value(o, table, row, params))
                        .collect(),
                );
            }
        }
        Ok(Rows {
            columns: picked
                .iter()
                .map(|o| match o {
                    Operand::Column(c) => c.clone(),
                    _ => value(o, table, &[], params),
                })
                .collect(),
            rows,
            truncated,
        })
    }
}

fn check_columns(e: &Expr, col: &dyn Fn(&str) -> Result<usize, SqlError>) -> Result<(), SqlError> {
    match e {
        Expr::Or(a, b) | Expr::And(a, b) => {
            check_columns(a, col)?;
            check_columns(b, col)
        }
        Expr::Cmp(a, _, b) => {
            for o in [a, b] {
                if let Operand::Column(c) = o {
                    col(c)?;
                }
            }
            Ok(())
        }
    }
}

fn value(o: &Operand, table: &Table, row: &[String], params: &[String]) -> String {
    match o {
        Operand::Lit(s) => s.clone(),
        Operand::Param(i) => params[*i].clone(),
        // 열 존재는 실행 전에 확인했다.
        Operand::Column(c) => table
            .columns
            .iter()
            .position(|x| x == c)
            .map(|i| row[i].clone())
            .unwrap_or_default(),
    }
}

/// `%`는 아무 글자열, `_`는 글자 하나. 영문 대소문자는 가리지 않는다.
pub(crate) fn like(pattern: &str, text: &str) -> bool {
    let p: Vec<char> = pattern.to_ascii_lowercase().chars().collect();
    let t: Vec<char> = text.to_ascii_lowercase().chars().collect();
    let (mut i, mut j, mut star) = (0, 0, None);
    while j < t.len() {
        match p.get(i) {
            Some('%') => {
                star = Some((i, j));
                i += 1;
            }
            Some(&c) if c == '_' || c == t[j] => {
                i += 1;
                j += 1;
            }
            _ => {
                let Some((si, sj)) = star else {
                    return false;
                };
                (i, j, star) = (si + 1, sj + 1, Some((si, sj + 1)));
            }
        }
    }
    p[i..].iter().all(|c| *c == '%')
}

fn eval(e: &Expr, table: &Table, row: &[String], params: &[String]) -> bool {
    match e {
        Expr::Or(a, b) => eval(a, table, row, params) || eval(b, table, row, params),
        Expr::And(a, b) => eval(a, table, row, params) && eval(b, table, row, params),
        Expr::Cmp(a, op, b) => {
            let (a, b) = (value(a, table, row, params), value(b, table, row, params));
            let order = || match (a.parse::<i64>(), b.parse::<i64>()) {
                (Ok(x), Ok(y)) => x.cmp(&y),
                _ => a.cmp(&b),
            };
            match op {
                Op::Eq => a == b,
                Op::Ne => a != b,
                Op::Lt => order().is_lt(),
                Op::Gt => order().is_gt(),
                Op::Le => order().is_le(),
                Op::Ge => order().is_ge(),
                Op::Like => like(&b, &a),
            }
        }
    }
}
