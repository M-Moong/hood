//! `sqlite3` 명령에서만 쓰는 넓은 SELECT: ORDER BY, LIMIT, GROUP BY, 집계 함수, DISTINCT, NULL, IS, IN.
//! 웹 인젝션 미션의 SQL은 `sql.rs`의 좁은 해석기 그대로다(보스의 풀이가 바뀌지 않게).
use crate::sql::{Op, Rows, SqlError, Table, Tok, catalog, lex, like};
use std::cmp::Ordering;

/// 괄호와 NOT이 겹치는 깊이, 돌려주는 행 수.
const MAX_DEPTH: usize = 32;

fn fail<T>(msg: impl Into<String>) -> Result<T, SqlError> {
    Err(SqlError(msg.into()))
}

#[derive(Debug, Clone, PartialEq)]
enum Value {
    Null,
    Text(String),
}

impl Value {
    fn number(&self) -> Option<f64> {
        match self {
            Self::Null => None,
            Self::Text(t) => t.parse().ok(),
        }
    }

    /// 정렬 순서: NULL이 먼저, 둘 다 수면 수로, 아니면 글자로.
    fn order(&self, other: &Self) -> Ordering {
        match (self, other) {
            (Self::Null, Self::Null) => Ordering::Equal,
            (Self::Null, _) => Ordering::Less,
            (_, Self::Null) => Ordering::Greater,
            (Self::Text(a), Self::Text(b)) => match (self.number(), other.number()) {
                (Some(x), Some(y)) => x.total_cmp(&y),
                (Some(_), None) => Ordering::Less,
                (None, Some(_)) => Ordering::Greater,
                _ => a.cmp(b),
            },
        }
    }

    fn shown(self) -> String {
        match self {
            Self::Null => String::new(),
            Self::Text(t) => t,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
enum Expr {
    Col(String),
    Lit(Value),
    /// (함수 이름 소문자, 인자. `None`은 `*`, DISTINCT인가)
    Agg(&'static str, Option<Box<Expr>>, bool),
}

#[derive(Debug)]
enum Cond {
    Or(Box<Cond>, Box<Cond>),
    And(Box<Cond>, Box<Cond>),
    Not(Box<Cond>),
    Cmp(Expr, Op, Expr),
    IsNull(Expr),
    In(Expr, Vec<Expr>),
}

#[derive(Debug)]
struct Part {
    distinct: bool,
    /// (식, 보여 줄 열 이름). 비어 있으면 `*`.
    items: Vec<(Expr, String)>,
    table: Option<String>,
    filter: Option<Cond>,
    group: Vec<Expr>,
    having: Option<Cond>,
}

#[derive(Debug)]
pub(crate) struct Query {
    /// (UNION ALL인가, SELECT). 첫 항목의 앞 값은 쓰지 않는다.
    parts: Vec<(bool, Part)>,
    order: Vec<(Expr, bool)>,
    limit: Option<usize>,
    offset: usize,
}

const AGGREGATES: &[&str] = &["count", "sum", "avg", "min", "max"];
const WORDS: &[&str] = &[
    "select", "from", "where", "and", "or", "union", "like", "order", "by", "group", "having",
    "limit", "offset", "as", "asc", "desc", "is", "not", "null", "in", "distinct", "all",
];

struct Parser {
    toks: Vec<Tok>,
    pos: usize,
    depth: usize,
}

impl Parser {
    fn kw(&mut self, word: &str) -> bool {
        let hit =
            matches!(self.toks.get(self.pos), Some(Tok::Ident(s)) if s.eq_ignore_ascii_case(word));
        self.pos += usize::from(hit);
        hit
    }

    fn eat(&mut self, t: &Tok) -> bool {
        let hit = self.toks.get(self.pos) == Some(t);
        self.pos += usize::from(hit);
        hit
    }

    fn expected<T>(&self, what: &str) -> Result<T, SqlError> {
        match self.toks.get(self.pos) {
            Some(Tok::Ident(w)) if w.eq_ignore_ascii_case("join") => fail(format!(
                "`{w}`는 이 실습에서 다루지 않는 SQL이에요. 표 하나씩 물어 주세요."
            )),
            Some(Tok::Ident(w) | Tok::Int(w) | Tok::Str(w)) => {
                fail(format!("문법 오류: `{w}` 근처에서 {what}이(가) 필요해요."))
            }
            Some(_) => fail(format!("문법 오류: {what}이(가) 필요해요.")),
            None => fail(format!("문법 오류: SQL이 끝났는데 {what}이(가) 필요해요.")),
        }
    }

    fn name(&mut self, what: &str) -> Result<String, SqlError> {
        match self.toks.get(self.pos) {
            Some(Tok::Ident(s)) if !WORDS.contains(&s.to_ascii_lowercase().as_str()) => {
                let s = s.clone();
                self.pos += 1;
                Ok(s)
            }
            _ => self.expected(what),
        }
    }

    fn number(&mut self) -> Result<usize, SqlError> {
        match self.toks.get(self.pos) {
            Some(Tok::Int(n)) => {
                let n = n.parse().unwrap_or(usize::MAX);
                self.pos += 1;
                Ok(n)
            }
            _ => self.expected("숫자"),
        }
    }

    /// 식 하나와, 열 이름으로 보여 줄 글.
    fn expr(&mut self) -> Result<(Expr, String), SqlError> {
        match self.toks.get(self.pos).cloned() {
            Some(Tok::Str(s)) => {
                self.pos += 1;
                Ok((Expr::Lit(Value::Text(s.clone())), format!("'{s}'")))
            }
            Some(Tok::Int(s)) => {
                self.pos += 1;
                Ok((Expr::Lit(Value::Text(s.clone())), s))
            }
            Some(Tok::Ident(s)) if s.eq_ignore_ascii_case("null") => {
                self.pos += 1;
                Ok((Expr::Lit(Value::Null), s))
            }
            _ => {
                let name = self.name("열 이름이나 값")?;
                let lower = name.to_ascii_lowercase();
                if !self.eat(&Tok::LParen) {
                    return Ok((Expr::Col(lower.clone()), lower));
                }
                let Some(f) = AGGREGATES.iter().find(|f| **f == lower) else {
                    return fail(format!(
                        "`{name}(…)` 함수는 이 실습에서 다루지 않아요. COUNT, SUM, AVG, MIN, MAX만 돼요."
                    ));
                };
                let distinct = self.kw("distinct");
                let (arg, shown) = if self.eat(&Tok::Star) {
                    if *f != "count" {
                        return fail(format!(
                            "`*`는 COUNT(*)에서만 써요. {name}(열)로 적어 주세요."
                        ));
                    }
                    (None, "*".to_string())
                } else {
                    let column = self.name("열 이름")?.to_ascii_lowercase();
                    (Some(Box::new(Expr::Col(column.clone()))), column)
                };
                if !self.eat(&Tok::RParen) {
                    return self.expected("닫는 괄호 `)`");
                }
                let d = if distinct { "DISTINCT " } else { "" };
                Ok((Expr::Agg(f, arg, distinct), format!("{name}({d}{shown})")))
            }
        }
    }

    fn or(&mut self) -> Result<Cond, SqlError> {
        let mut left = self.and()?;
        while self.kw("or") {
            left = Cond::Or(Box::new(left), Box::new(self.and()?));
        }
        Ok(left)
    }

    fn and(&mut self) -> Result<Cond, SqlError> {
        let mut left = self.not()?;
        while self.kw("and") {
            left = Cond::And(Box::new(left), Box::new(self.not()?));
        }
        Ok(left)
    }

    fn not(&mut self) -> Result<Cond, SqlError> {
        self.depth += 1;
        if self.depth > MAX_DEPTH {
            return fail("조건이 너무 깊게 겹쳤어요.");
        }
        let found = if self.kw("not") {
            Cond::Not(Box::new(self.not()?))
        } else if self.eat(&Tok::LParen) {
            let inner = self.or()?;
            if !self.eat(&Tok::RParen) {
                return self.expected("닫는 괄호 `)`");
            }
            inner
        } else {
            self.compare()?
        };
        self.depth -= 1;
        Ok(found)
    }

    fn compare(&mut self) -> Result<Cond, SqlError> {
        let left = self.expr()?.0;
        if self.kw("is") {
            let not = self.kw("not");
            if !self.kw("null") {
                return self.expected("NULL");
            }
            let c = Cond::IsNull(left);
            return Ok(if not { Cond::Not(Box::new(c)) } else { c });
        }
        let not = self.kw("not");
        let c = if self.kw("in") {
            if !self.eat(&Tok::LParen) {
                return self.expected("여는 괄호 `(`");
            }
            let mut list = vec![self.expr()?.0];
            while self.eat(&Tok::Comma) {
                list.push(self.expr()?.0);
            }
            if !self.eat(&Tok::RParen) {
                return self.expected("닫는 괄호 `)`");
            }
            Cond::In(left, list)
        } else if self.kw("like") {
            Cond::Cmp(left, Op::Like, self.expr()?.0)
        } else {
            match self.toks.get(self.pos) {
                Some(Tok::Op(op)) if !not => {
                    let op = *op;
                    self.pos += 1;
                    Cond::Cmp(left, op, self.expr()?.0)
                }
                _ => return self.expected("비교 연산자(=, !=, <, >, LIKE)"),
            }
        };
        Ok(if not { Cond::Not(Box::new(c)) } else { c })
    }

    fn part(&mut self) -> Result<Part, SqlError> {
        if !self.kw("select") {
            return self.expected("SELECT");
        }
        let distinct = self.kw("distinct");
        let mut items = Vec::new();
        if !self.eat(&Tok::Star) {
            loop {
                let (e, mut shown) = self.expr()?;
                if self.kw("as") {
                    shown = self.name("별명")?;
                } else if let Ok(alias) = self.name("별명") {
                    shown = alias;
                }
                items.push((e, shown));
                if !self.eat(&Tok::Comma) {
                    break;
                }
            }
        }
        let table = if self.kw("from") {
            Some(self.name("표 이름")?.to_ascii_lowercase())
        } else if items.is_empty() {
            return self.expected("FROM");
        } else {
            None
        };
        let filter = if self.kw("where") {
            Some(self.or()?)
        } else {
            None
        };
        let (mut group, mut having) = (Vec::new(), None);
        if self.kw("group") {
            if !self.kw("by") {
                return self.expected("BY");
            }
            loop {
                group.push(self.expr()?.0);
                if !self.eat(&Tok::Comma) {
                    break;
                }
            }
            if self.kw("having") {
                having = Some(self.or()?);
            }
        }
        Ok(Part {
            distinct,
            items,
            table,
            filter,
            group,
            having,
        })
    }
}

impl Query {
    pub(crate) fn parse(sql: &str) -> Result<Self, SqlError> {
        let mut p = Parser {
            toks: lex(sql)?,
            pos: 0,
            depth: 0,
        };
        let mut parts = vec![(false, p.part()?)];
        while p.kw("union") {
            let all = p.kw("all");
            parts.push((all, p.part()?));
        }
        let mut order = Vec::new();
        if p.kw("order") {
            if !p.kw("by") {
                return p.expected("BY");
            }
            loop {
                let e = p.expr()?.0;
                let desc = p.kw("desc");
                if !desc {
                    p.kw("asc");
                }
                order.push((e, desc));
                if !p.eat(&Tok::Comma) {
                    break;
                }
            }
        }
        let (mut limit, mut offset) = (None, 0);
        if p.kw("limit") {
            limit = Some(p.number()?);
            if p.kw("offset") {
                offset = p.number()?;
            } else if p.eat(&Tok::Comma) {
                (offset, limit) = (limit.unwrap_or(0), Some(p.number()?));
            }
        }
        let ended = p.eat(&Tok::Semi);
        if p.pos < p.toks.len() {
            return if ended {
                fail("한 번에 한 문장만 실행할 수 있어요. `;` 뒤에 다른 SQL을 이을 수 없어요.")
            } else {
                p.expected("문장의 끝")
            };
        }
        Ok(Self {
            parts,
            order,
            limit,
            offset,
        })
    }

    pub(crate) fn run(&self, tables: &[Table]) -> Result<Rows, SqlError> {
        let mut columns = Vec::new();
        // 줄마다 (보여 줄 값, 정렬 기준 값).
        let mut rows: Vec<(Vec<Value>, Vec<Value>)> = Vec::new();
        for (i, (all, part)) in self.parts.iter().enumerate() {
            let (names, found) = part.run(tables, &self.order)?;
            if i == 0 {
                columns = names;
            } else if columns.len() != names.len() {
                return Err(SqlError::real(
                    "SELECTs to the left and right of UNION do not have the same number of result columns",
                    format!(
                        "UNION 앞뒤의 열 개수가 달라요. (앞 {}개, 뒤 {}개)",
                        columns.len(),
                        names.len()
                    ),
                ));
            }
            rows.extend(found);
            if i > 0 && !all {
                let mut seen: Vec<Vec<Value>> = Vec::new();
                rows.retain(|r| {
                    let fresh = !seen.contains(&r.0);
                    if fresh {
                        seen.push(r.0.clone());
                    }
                    fresh
                });
            }
        }
        rows.sort_by(|a, b| {
            for ((x, y), (_, desc)) in a.1.iter().zip(&b.1).zip(&self.order) {
                let o = if *desc { y.order(x) } else { x.order(y) };
                if o != Ordering::Equal {
                    return o;
                }
            }
            Ordering::Equal
        });
        let kept = rows
            .into_iter()
            .skip(self.offset)
            .take(self.limit.unwrap_or(usize::MAX));
        let mut out: Vec<Vec<String>> = kept
            .map(|(row, _)| row.into_iter().map(Value::shown).collect())
            .collect();
        let truncated = out.len() > crate::sql::MAX_ROWS;
        out.truncate(crate::sql::MAX_ROWS);
        Ok(Rows {
            columns,
            rows: out,
            truncated,
        })
    }
}

type Grouped = (Vec<String>, Vec<(Vec<Value>, Vec<Value>)>);

impl Part {
    fn run(&self, tables: &[Table], order: &[(Expr, bool)]) -> Result<Grouped, SqlError> {
        let catalog = catalog(tables);
        let none = Table {
            name: String::new(),
            columns: Vec::new(),
            rows: vec![Vec::new()],
        };
        let table = match &self.table {
            None => &none,
            Some(name) if *name == catalog.name => &catalog,
            Some(name) => tables
                .iter()
                .find(|t| t.name.eq_ignore_ascii_case(name))
                .ok_or_else(|| {
                    SqlError::real(
                        format!("no such table: {name}"),
                        format!("`{name}` 표가 없어요."),
                    )
                })?,
        };
        let items: Vec<(Expr, String)> = if self.items.is_empty() {
            table
                .columns
                .iter()
                .map(|c| (Expr::Col(c.clone()), c.clone()))
                .collect()
        } else {
            self.items.clone()
        };
        // ORDER BY 2, ORDER BY 별명은 결과 열을 가리킨다.
        let keys = order
            .iter()
            .map(|(e, _)| {
                let by_position = match e {
                    Expr::Lit(Value::Text(n)) => n.parse::<usize>().ok(),
                    _ => None,
                };
                if let Some(n) = by_position {
                    return match n.checked_sub(1).and_then(|i| items.get(i)) {
                        Some((item, _)) => Ok(item.clone()),
                        None => fail(format!(
                            "ORDER BY {n}: 결과 열은 1번부터 {}번까지예요.",
                            items.len()
                        )),
                    };
                }
                let alias = items
                    .iter()
                    .find(|(_, name)| matches!(e, Expr::Col(c) if name.eq_ignore_ascii_case(c)));
                Ok(alias.map_or_else(|| e.clone(), |(item, _)| item.clone()))
            })
            .collect::<Result<Vec<_>, _>>()?;
        let col = |name: &str| {
            table
                .columns
                .iter()
                .position(|c| c.eq_ignore_ascii_case(name))
                .ok_or_else(|| {
                    SqlError::real(
                        format!("no such column: {name}"),
                        format!("`{name}` 열이 없어요."),
                    )
                })
        };
        for e in items.iter().map(|i| &i.0).chain(&keys).chain(&self.group) {
            check(e, &col)?;
        }
        if let Some(f) = &self.filter {
            check_cond(f, &col)?;
        }
        let ctx = Ctx { table };
        let picked: Vec<&Vec<String>> = table
            .rows
            .iter()
            .filter(|row| {
                self.filter
                    .as_ref()
                    .is_none_or(|f| ctx.holds(f, &[*row]) == Some(true))
            })
            .collect();
        let aggregated = !self.group.is_empty()
            || items
                .iter()
                .map(|i| &i.0)
                .chain(&keys)
                .any(|e| matches!(e, Expr::Agg(..)));
        let mut groups: Vec<Vec<&Vec<String>>> = Vec::new();
        if !aggregated {
            groups = picked.into_iter().map(|r| vec![r]).collect();
        } else if self.group.is_empty() {
            groups.push(picked);
        } else {
            let mut found: Vec<(Vec<Value>, Vec<&Vec<String>>)> = Vec::new();
            for row in picked {
                let key: Vec<Value> = self
                    .group
                    .iter()
                    .map(|e| ctx.value(e, std::slice::from_ref(&row)))
                    .collect();
                match found.iter_mut().find(|g| g.0 == key) {
                    Some(g) => g.1.push(row),
                    None => found.push((key, vec![row])),
                }
            }
            found.sort_by(|a, b| {
                a.0.iter()
                    .zip(&b.0)
                    .map(|(x, y)| x.order(y))
                    .find(|o| *o != Ordering::Equal)
                    .unwrap_or(Ordering::Equal)
            });
            groups = found.into_iter().map(|g| g.1).collect();
        }
        let mut rows: Vec<(Vec<Value>, Vec<Value>)> = Vec::new();
        for group in &groups {
            if let Some(h) = &self.having
                && ctx.holds(h, group) != Some(true)
            {
                continue;
            }
            let shown: Vec<Value> = items.iter().map(|i| ctx.value(&i.0, group)).collect();
            if self.distinct && rows.iter().any(|r| r.0 == shown) {
                continue;
            }
            let sort = keys.iter().map(|e| ctx.value(e, group)).collect();
            rows.push((shown, sort));
        }
        Ok((items.into_iter().map(|i| i.1).collect(), rows))
    }
}

fn check(e: &Expr, col: &dyn Fn(&str) -> Result<usize, SqlError>) -> Result<(), SqlError> {
    match e {
        Expr::Col(c) => col(c).map(|_| ()),
        Expr::Agg(_, Some(arg), _) => check(arg, col),
        _ => Ok(()),
    }
}

fn check_cond(c: &Cond, col: &dyn Fn(&str) -> Result<usize, SqlError>) -> Result<(), SqlError> {
    match c {
        Cond::Or(a, b) | Cond::And(a, b) => {
            check_cond(a, col)?;
            check_cond(b, col)
        }
        Cond::Not(a) => check_cond(a, col),
        Cond::IsNull(e) => check(e, col),
        Cond::Cmp(a, _, b) => {
            for e in [a, b] {
                if matches!(e, Expr::Agg(..)) {
                    return fail(
                        "misuse of aggregate function: WHERE 안에는 COUNT 같은 집계 함수를 못 써요.",
                    );
                }
                check(e, col)?;
            }
            Ok(())
        }
        Cond::In(e, list) => {
            check(e, col)?;
            list.iter().try_for_each(|e| check(e, col))
        }
    }
}

struct Ctx<'a> {
    table: &'a Table,
}

impl Ctx<'_> {
    /// 묶음(집계가 아니면 한 줄)에서 식의 값.
    fn value(&self, e: &Expr, rows: &[&Vec<String>]) -> Value {
        let cell = |name: &str, row: &Vec<String>| {
            let i = self
                .table
                .columns
                .iter()
                .position(|c| c.eq_ignore_ascii_case(name));
            i.and_then(|i| row.get(i))
                .map_or(Value::Null, |v| Value::Text(v.clone()))
        };
        let (f, arg, distinct) = match e {
            Expr::Lit(v) => return v.clone(),
            Expr::Col(c) => return rows.last().map_or(Value::Null, |r| cell(c, r)),
            Expr::Agg(f, arg, distinct) => (*f, arg, *distinct),
        };
        let Some(Expr::Col(c)) = arg.as_deref() else {
            return Value::Text(rows.len().to_string());
        };
        let mut values: Vec<Value> = rows.iter().map(|r| cell(c, r)).collect();
        if distinct {
            values.sort_by(Value::order);
            values.dedup();
        }
        let numbers: Vec<f64> = values.iter().map(|v| v.number().unwrap_or(0.0)).collect();
        let sum: f64 = numbers.iter().sum();
        let real = |x: f64| {
            let text = format!("{x}");
            Value::Text(if text.contains('.') {
                text
            } else {
                format!("{text}.0")
            })
        };
        match f {
            "count" => Value::Text(values.len().to_string()),
            _ if values.is_empty() => Value::Null,
            "sum" if numbers.iter().all(|n| n.fract() == 0.0) => Value::Text(format!("{sum}")),
            "sum" => real(sum),
            "avg" => real(sum / values.len() as f64),
            "min" => values
                .into_iter()
                .min_by(Value::order)
                .unwrap_or(Value::Null),
            _ => values
                .into_iter()
                .max_by(Value::order)
                .unwrap_or(Value::Null),
        }
    }

    /// SQL의 세 갈래 논리: NULL과 견주면 참도 거짓도 아니다(`None`).
    fn holds(&self, c: &Cond, rows: &[&Vec<String>]) -> Option<bool> {
        match c {
            Cond::Or(a, b) => match (self.holds(a, rows), self.holds(b, rows)) {
                (Some(true), _) | (_, Some(true)) => Some(true),
                (Some(false), Some(false)) => Some(false),
                _ => None,
            },
            Cond::And(a, b) => match (self.holds(a, rows), self.holds(b, rows)) {
                (Some(false), _) | (_, Some(false)) => Some(false),
                (Some(true), Some(true)) => Some(true),
                _ => None,
            },
            Cond::Not(a) => self.holds(a, rows).map(|v| !v),
            Cond::IsNull(e) => Some(self.value(e, rows) == Value::Null),
            Cond::In(e, list) => {
                let v = self.value(e, rows);
                if v == Value::Null {
                    return None;
                }
                Some(
                    list.iter()
                        .any(|x| v.order(&self.value(x, rows)) == Ordering::Equal),
                )
            }
            Cond::Cmp(a, op, b) => {
                let (a, b) = (self.value(a, rows), self.value(b, rows));
                let (Value::Text(x), Value::Text(y)) = (&a, &b) else {
                    return None;
                };
                let o = a.order(&b);
                Some(match op {
                    Op::Eq => o == Ordering::Equal,
                    Op::Ne => o != Ordering::Equal,
                    Op::Lt => o.is_lt(),
                    Op::Gt => o.is_gt(),
                    Op::Le => o.is_le(),
                    Op::Ge => o.is_ge(),
                    Op::Like => like(y, x),
                })
            }
        }
    }
}
