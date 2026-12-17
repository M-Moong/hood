//! `awk`의 작은 부분: 칸, `-F`, 조건과 `/정규식/`, BEGIN·END, NR·NF, 변수·배열, if·for, print·printf.
//! 파일 쓰기, 외부 파이프, `system()`은 없다(실제 프로세스를 띄우지 않는다).
use std::cmp::Ordering;
use std::collections::HashMap;

use regex::Regex;

use crate::cmds::{CmdOut, errline};
use crate::grep::compile;
use crate::parse::{is_name, unescape};
use crate::session::Session;

/// 프로그램 길이 상한(변수로 길게 만들어 넣어도 해석기 스택이 넘치지 않게).
const MAX_PROGRAM: usize = 1024;
/// 괄호·중괄호가 겹치는 깊이.
const MAX_DEPTH: usize = 48;
/// 작업량 상한(문장 하나가 1, 긴 글을 만들면 더).
const MAX_WORK: usize = 2_000_000;
/// 값 하나의 길이, 배열 원소 수, 칸 번호의 상한.
const MAX_STRING: usize = 64 * 1024;
const MAX_ENTRIES: usize = 10_000;
const MAX_FIELD: usize = 10_000;

fn soon(what: &str) -> String {
    format!(
        "awk: 이 실습의 awk는 {what} 아직 지원하지 않아요.\n  → 칸 출력, 조건, BEGIN·END, 배열, if·for, print·printf 는 돼요.\n"
    )
}

fn syntax(what: &str) -> String {
    format!(
        "awk: syntax error: {what}\n  → 중괄호·괄호·따옴표의 짝을 확인해 주세요. 예: awk '{{print $1}}' 파일\n"
    )
}

#[derive(Clone, PartialEq, Debug)]
enum Token {
    Num(f64),
    Str(String),
    Regex(String),
    Name(String),
    Op(&'static str),
    /// `;`와 줄바꿈.
    Semi,
    End,
}

const OPS: &[&str] = &[
    "+=", "-=", "*=", "/=", "%=", "^=", "==", "<=", ">=", "!=", "!~", "++", "--", "&&", "||", ">>",
    "{", "}", "(", ")", "[", "]", ",", "+", "-", "*", "/", "%", "^", "!", "<", ">", "=", "~", "?",
    ":", "$", "|",
];

fn lex(program: &str) -> Result<Vec<Token>, String> {
    let s: Vec<char> = program.chars().collect();
    let (mut tokens, mut i) = (Vec::new(), 0);
    while i < s.len() {
        let c = s[i];
        // `/`가 나눗셈인지 정규식의 시작인지는 앞이 값인가로 가른다.
        let after_value = matches!(
            tokens.last(),
            Some(
                Token::Num(_) | Token::Str(_) | Token::Name(_) | Token::Op(")" | "]" | "++" | "--")
            )
        );
        if matches!(c, ' ' | '\t' | '\r') {
            i += 1;
        } else if c == '#' {
            while i < s.len() && s[i] != '\n' {
                i += 1;
            }
        } else if matches!(c, ';' | '\n') {
            tokens.push(Token::Semi);
            i += 1;
        } else if c == '"' {
            let mut raw = String::new();
            i += 1;
            loop {
                match s.get(i) {
                    Some('"') => break,
                    Some('\\') if i + 1 < s.len() => {
                        raw.push('\\');
                        raw.push(s[i + 1]);
                        i += 2;
                    }
                    Some(&c) => {
                        raw.push(c);
                        i += 1;
                    }
                    None => return Err(syntax("unterminated string")),
                }
            }
            i += 1;
            tokens.push(Token::Str(unescape(&raw.replace("\\\"", "\"")).0));
        } else if c == '/' && !after_value {
            let (mut raw, mut in_class) = (String::new(), false);
            i += 1;
            loop {
                match s.get(i) {
                    Some('/') if !in_class => break,
                    Some('\\') if i + 1 < s.len() => {
                        match s[i + 1] {
                            '/' => raw.push('/'),
                            'n' => raw.push('\n'),
                            't' => raw.push('\t'),
                            other => {
                                raw.push('\\');
                                raw.push(other);
                            }
                        }
                        i += 2;
                    }
                    Some(&c) => {
                        in_class = (in_class || c == '[') && !(c == ']' && !raw.ends_with('['));
                        raw.push(c);
                        i += 1;
                    }
                    None => return Err(syntax("unterminated regexp")),
                }
            }
            i += 1;
            tokens.push(Token::Regex(raw));
        } else if c.is_ascii_digit() || (c == '.' && s.get(i + 1).is_some_and(char::is_ascii_digit))
        {
            let rest: String = s[i..].iter().collect();
            let len = numeric_prefix(&rest);
            tokens.push(Token::Num(rest[..len].parse().unwrap_or(0.0)));
            i += len;
        } else if c.is_ascii_alphabetic() || c == '_' {
            let start = i;
            while s
                .get(i)
                .is_some_and(|c| c.is_ascii_alphanumeric() || *c == '_')
            {
                i += 1;
            }
            tokens.push(Token::Name(s[start..i].iter().collect()));
        } else {
            let rest: String = s[i..(i + 2).min(s.len())].iter().collect();
            let Some(op) = OPS.iter().find(|op| rest.starts_with(**op)) else {
                return Err(syntax(&format!("unexpected character `{c}'")));
            };
            tokens.push(Token::Op(op));
            i += op.len();
        }
    }
    Ok(tokens)
}

/// 글 앞쪽의 숫자 부분 길이(바이트).
fn numeric_prefix(s: &str) -> usize {
    let b = s.as_bytes();
    let digits = |from: usize| b[from..].iter().take_while(|c| c.is_ascii_digit()).count();
    let mut i = usize::from(matches!(b.first(), Some(b'+' | b'-')));
    let whole = digits(i);
    i += whole;
    let mut fraction = 0;
    if b.get(i) == Some(&b'.') {
        fraction = digits(i + 1);
        i += 1 + fraction;
    }
    if whole + fraction == 0 {
        return 0;
    }
    if matches!(b.get(i), Some(b'e' | b'E')) {
        let sign = usize::from(matches!(b.get(i + 1), Some(b'+' | b'-')));
        let exp = digits((i + 1 + sign).min(b.len()));
        if exp > 0 {
            i += 1 + sign + exp;
        }
    }
    i
}

fn to_number(s: &str) -> f64 {
    let s = s.trim_start();
    s[..numeric_prefix(s)].parse().unwrap_or(0.0)
}

/// 입력에서 온 글이 통째로 숫자인가(그러면 숫자로 비교한다).
fn looks_numeric(s: &str) -> bool {
    let s = s.trim();
    !s.is_empty() && numeric_prefix(s) == s.len()
}

/// `%e`의 지수를 C처럼 두 자리 이상으로.
fn exponential(x: f64, precision: usize) -> (String, i32) {
    let text = format!("{x:.precision$e}");
    let (mantissa, exp) = text.split_once('e').unwrap_or((&text, "0"));
    (mantissa.to_string(), exp.parse().unwrap_or(0))
}

fn general(x: f64, precision: usize) -> String {
    let precision = precision.max(1);
    if !x.is_finite() {
        return x.to_string();
    }
    let (mantissa, exp) = exponential(x, precision - 1);
    let trim = |s: String| {
        if s.contains('.') {
            s.trim_end_matches('0').trim_end_matches('.').to_string()
        } else {
            s
        }
    };
    if x != 0.0 && (exp < -4 || exp >= precision as i32) {
        let sign = if exp < 0 { '-' } else { '+' };
        format!("{}e{sign}{:02}", trim(mantissa), exp.abs())
    } else {
        let decimals = (precision as i32 - 1 - exp).max(0) as usize;
        trim(format!("{x:.decimals$}"))
    }
}

/// 숫자를 글로: 정수는 그대로, 아니면 `%.6g`.
fn number_text(n: f64) -> String {
    if n.fract() == 0.0 && n.abs() < 9e18 {
        format!("{}", n as i64)
    } else {
        general(n, 6)
    }
}

#[derive(Clone, Debug)]
enum Value {
    Num(f64),
    Str(String),
    /// 입력에서 온 글. 숫자처럼 생겼으면 숫자로도 친다.
    Input(String),
    /// 아직 안 정한 변수: 0이자 빈 글.
    Nil,
}

impl Value {
    fn num(&self) -> f64 {
        match self {
            Self::Num(n) => *n,
            Self::Str(s) | Self::Input(s) => to_number(s),
            Self::Nil => 0.0,
        }
    }

    fn text(&self) -> String {
        match self {
            Self::Num(n) => number_text(*n),
            Self::Str(s) | Self::Input(s) => s.clone(),
            Self::Nil => String::new(),
        }
    }

    fn truth(&self) -> bool {
        match self {
            Self::Num(n) => *n != 0.0,
            Self::Input(s) if looks_numeric(s) => to_number(s) != 0.0,
            Self::Str(s) | Self::Input(s) => !s.is_empty(),
            Self::Nil => false,
        }
    }

    fn numeric(&self) -> bool {
        match self {
            Self::Num(_) | Self::Nil => true,
            Self::Input(s) => looks_numeric(s),
            Self::Str(_) => false,
        }
    }
}

fn compare(a: &Value, b: &Value) -> Ordering {
    if a.numeric() && b.numeric() {
        a.num().partial_cmp(&b.num()).unwrap_or(Ordering::Equal)
    } else {
        a.text().cmp(&b.text())
    }
}

enum Expr {
    Num(f64),
    Str(String),
    /// 혼자 쓴 `/re/`는 `$0 ~ /re/`.
    Regex(Regex),
    Field(Box<Expr>),
    Var(String),
    Index(String, Box<Expr>),
    /// `print (a, b)`의 괄호 목록.
    List(Vec<Expr>),
    Assign(Box<Expr>, Option<char>, Box<Expr>),
    /// (대상, 더할 값, 앞에 붙였는가)
    Step(Box<Expr>, f64, bool),
    Neg(Box<Expr>),
    Plus(Box<Expr>),
    Not(Box<Expr>),
    Math(char, Box<Expr>, Box<Expr>),
    Concat(Box<Expr>, Box<Expr>),
    Compare(&'static str, Box<Expr>, Box<Expr>),
    /// (왼쪽, 정규식, 부정)
    Match(Box<Expr>, Box<Expr>, bool),
    And(Box<Expr>, Box<Expr>),
    Or(Box<Expr>, Box<Expr>),
    In(Box<Expr>, String),
    Cond(Box<Expr>, Box<Expr>, Box<Expr>),
    Call(String, Vec<Expr>),
}

enum Stmt {
    Print(Vec<Expr>),
    Printf(Vec<Expr>),
    Expr(Expr),
    Block(Vec<Stmt>),
    If(Expr, Box<Stmt>, Option<Box<Stmt>>),
    For(
        Option<Box<Stmt>>,
        Option<Expr>,
        Option<Box<Stmt>>,
        Box<Stmt>,
    ),
    ForIn(String, String, Box<Stmt>),
    Next,
    Exit(Option<Expr>),
}

enum Pattern {
    Always,
    When(Expr),
    Range(Expr, Expr),
}

struct Rule {
    pattern: Pattern,
    body: Option<Stmt>,
    open: bool,
}

#[derive(Default)]
struct Program {
    begin: Vec<Stmt>,
    rules: Vec<Rule>,
    end: Vec<Stmt>,
}

struct Parser {
    tokens: Vec<Token>,
    pos: usize,
    depth: usize,
}

/// 함수 이름과 인자 수의 범위.
const FUNCTIONS: &[(&str, usize, usize)] = &[
    ("length", 0, 1),
    ("substr", 2, 3),
    ("index", 2, 2),
    ("split", 2, 3),
    ("toupper", 1, 1),
    ("tolower", 1, 1),
    ("int", 1, 1),
    ("sprintf", 1, 64),
];

const MISSING: &[&str] = &[
    "sub", "gsub", "gensub", "match", "getline", "close", "fflush", "rand", "srand", "sin", "cos",
    "atan2", "exp", "log", "sqrt", "strftime", "systime", "mktime", "asort", "asorti", "strtonum",
    "while", "do", "break", "continue", "function", "func", "return", "delete", "nextfile",
    "switch",
];

impl Parser {
    fn peek(&self) -> &Token {
        self.tokens.get(self.pos).unwrap_or(&Token::End)
    }

    fn peek_at(&self, ahead: usize) -> &Token {
        self.tokens.get(self.pos + ahead).unwrap_or(&Token::End)
    }

    fn next(&mut self) -> Token {
        let t = self.peek().clone();
        self.pos += 1;
        t
    }

    fn is(&self, op: &str) -> bool {
        matches!(self.peek(), Token::Op(o) if *o == op)
    }

    fn eat(&mut self, op: &str) -> bool {
        let hit = self.is(op);
        self.pos += usize::from(hit);
        hit
    }

    fn expect(&mut self, op: &str) -> Result<(), String> {
        if self.eat(op) {
            Ok(())
        } else {
            Err(syntax(&format!("expected `{op}'")))
        }
    }

    fn word(&mut self, word: &str) -> bool {
        let hit = matches!(self.peek(), Token::Name(n) if n == word);
        self.pos += usize::from(hit);
        hit
    }

    fn semis(&mut self) {
        while *self.peek() == Token::Semi {
            self.pos += 1;
        }
    }

    fn deeper(&mut self) -> Result<(), String> {
        self.depth += 1;
        if self.depth > MAX_DEPTH {
            return Err(syntax("괄호를 너무 깊게 겹쳤어요"));
        }
        Ok(())
    }

    fn program(&mut self) -> Result<Program, String> {
        let mut p = Program::default();
        loop {
            self.semis();
            if *self.peek() == Token::End {
                return Ok(p);
            }
            if self.word("BEGIN") {
                let body = self.block()?;
                p.begin.push(body);
                continue;
            }
            if self.word("END") {
                let body = self.block()?;
                p.end.push(body);
                continue;
            }
            let pattern = if self.is("{") {
                Pattern::Always
            } else {
                let first = self.expr(false)?;
                if self.eat(",") {
                    self.semis();
                    Pattern::Range(first, self.expr(false)?)
                } else {
                    Pattern::When(first)
                }
            };
            let body = if self.is("{") {
                Some(self.block()?)
            } else if matches!(self.peek(), Token::Semi | Token::End) {
                None
            } else {
                return Err(syntax("unexpected token"));
            };
            p.rules.push(Rule {
                pattern,
                body,
                open: false,
            });
        }
    }

    fn block(&mut self) -> Result<Stmt, String> {
        self.expect("{")?;
        self.deeper()?;
        let mut body = Vec::new();
        loop {
            self.semis();
            if self.eat("}") {
                break;
            }
            body.push(self.stmt()?);
            if !matches!(self.peek(), Token::Semi | Token::Op("}"))
                && !matches!(
                    body.last(),
                    Some(Stmt::Block(_) | Stmt::If(..) | Stmt::For(..))
                )
            {
                return Err(syntax("문장 사이에는 ; 가 필요해요"));
            }
        }
        self.depth -= 1;
        Ok(Stmt::Block(body))
    }

    fn stmt(&mut self) -> Result<Stmt, String> {
        self.deeper()?;
        let s = self.stmt_inner()?;
        self.depth -= 1;
        Ok(s)
    }

    fn stmt_inner(&mut self) -> Result<Stmt, String> {
        if self.is("{") {
            return self.block();
        }
        if *self.peek() == Token::Semi {
            return Ok(Stmt::Block(Vec::new()));
        }
        if self.word("if") {
            self.expect("(")?;
            let cond = self.expr(false)?;
            self.expect(")")?;
            self.semis();
            let then = Box::new(self.stmt()?);
            let mark = self.pos;
            self.semis();
            let other = if self.word("else") {
                self.semis();
                Some(Box::new(self.stmt()?))
            } else {
                self.pos = mark;
                None
            };
            return Ok(Stmt::If(cond, then, other));
        }
        if self.word("for") {
            return self.for_loop();
        }
        if self.word("print") {
            return Ok(Stmt::Print(self.print_args()?));
        }
        if self.word("printf") {
            let args = self.print_args()?;
            if args.is_empty() {
                return Err(syntax("printf: no arguments"));
            }
            return Ok(Stmt::Printf(args));
        }
        if self.word("next") {
            return Ok(Stmt::Next);
        }
        if self.word("exit") {
            let code = if matches!(self.peek(), Token::Semi | Token::Op("}") | Token::End) {
                None
            } else {
                Some(self.expr(false)?)
            };
            return Ok(Stmt::Exit(code));
        }
        Ok(Stmt::Expr(self.expr(false)?))
    }

    fn for_loop(&mut self) -> Result<Stmt, String> {
        self.expect("(")?;
        if let (Token::Name(key), Token::Name(kw), Token::Name(array), Token::Op(")")) = (
            self.peek(),
            self.peek_at(1),
            self.peek_at(2),
            self.peek_at(3),
        ) && kw == "in"
        {
            let (key, array) = (key.clone(), array.clone());
            self.pos += 4;
            self.semis();
            return Ok(Stmt::ForIn(key, array, Box::new(self.stmt()?)));
        }
        let init = if *self.peek() == Token::Semi {
            None
        } else {
            Some(Box::new(self.stmt()?))
        };
        if self.next() != Token::Semi {
            return Err(syntax("for (시작; 조건; 증가)"));
        }
        let cond = if *self.peek() == Token::Semi {
            None
        } else {
            Some(self.expr(false)?)
        };
        if self.next() != Token::Semi {
            return Err(syntax("for (시작; 조건; 증가)"));
        }
        let step = if self.is(")") {
            None
        } else {
            Some(Box::new(self.stmt()?))
        };
        self.expect(")")?;
        self.semis();
        Ok(Stmt::For(init, cond, step, Box::new(self.stmt()?)))
    }

    fn print_args(&mut self) -> Result<Vec<Expr>, String> {
        let mut args = Vec::new();
        if !matches!(
            self.peek(),
            Token::Semi | Token::End | Token::Op("}" | ">" | ">>" | "|")
        ) {
            args.push(self.expr(true)?);
            while self.eat(",") {
                self.semis();
                args.push(self.expr(true)?);
            }
        }
        if self.is("|") {
            return Err(soon(
                "다른 명령으로 넘기는 print | \"…\" 는(awk … | 명령 으로 써 주세요)",
            ));
        }
        if self.is(">") || self.is(">>") {
            return Err(soon("print > 파일 은(awk … > 파일 로 써 주세요)"));
        }
        if let [Expr::List(_)] = args.as_slice()
            && let Some(Expr::List(list)) = args.pop()
        {
            return Ok(list);
        }
        Ok(args)
    }

    /// `no_gt`: `print`의 인자에서 `>`는 비교가 아니다.
    fn expr(&mut self, no_gt: bool) -> Result<Expr, String> {
        self.deeper()?;
        let left = self.ternary(no_gt)?;
        let op = match self.peek() {
            Token::Op(op @ ("=" | "+=" | "-=" | "*=" | "/=" | "%=" | "^=")) => Some(*op),
            _ => None,
        };
        let e = match op {
            Some(op) => {
                if !matches!(left, Expr::Var(_) | Expr::Index(..) | Expr::Field(_)) {
                    return Err(syntax("= 의 왼쪽은 변수나 $칸이어야 해요"));
                }
                self.pos += 1;
                let value = self.expr(no_gt)?;
                let math = op.chars().next().filter(|c| *c != '=');
                Expr::Assign(Box::new(left), math, Box::new(value))
            }
            None => left,
        };
        self.depth -= 1;
        Ok(e)
    }

    fn ternary(&mut self, no_gt: bool) -> Result<Expr, String> {
        let cond = self.or(no_gt)?;
        if !self.eat("?") {
            return Ok(cond);
        }
        let a = self.expr(no_gt)?;
        self.expect(":")?;
        let b = self.expr(no_gt)?;
        Ok(Expr::Cond(Box::new(cond), Box::new(a), Box::new(b)))
    }

    fn or(&mut self, no_gt: bool) -> Result<Expr, String> {
        let mut left = self.and(no_gt)?;
        while self.eat("||") {
            self.semis();
            left = Expr::Or(Box::new(left), Box::new(self.and(no_gt)?));
        }
        Ok(left)
    }

    fn and(&mut self, no_gt: bool) -> Result<Expr, String> {
        let mut left = self.membership(no_gt)?;
        while self.eat("&&") {
            self.semis();
            left = Expr::And(Box::new(left), Box::new(self.membership(no_gt)?));
        }
        Ok(left)
    }

    fn membership(&mut self, no_gt: bool) -> Result<Expr, String> {
        let mut left = self.matching(no_gt)?;
        while self.word("in") {
            let Token::Name(array) = self.next() else {
                return Err(syntax("in 뒤에는 배열 이름이 와요"));
            };
            left = Expr::In(Box::new(left), array);
        }
        Ok(left)
    }

    fn matching(&mut self, no_gt: bool) -> Result<Expr, String> {
        let mut left = self.comparison(no_gt)?;
        loop {
            let negate = self.is("!~");
            if !negate && !self.is("~") {
                return Ok(left);
            }
            self.pos += 1;
            let right = self.comparison(no_gt)?;
            left = Expr::Match(Box::new(left), Box::new(right), negate);
        }
    }

    fn comparison(&mut self, no_gt: bool) -> Result<Expr, String> {
        let left = self.concat()?;
        match self.peek() {
            Token::Op(op @ ("<" | "<=" | "==" | "!=" | ">=" | ">"))
                if !(no_gt && matches!(*op, ">")) =>
            {
                let op = *op;
                self.pos += 1;
                let right = self.concat()?;
                Ok(Expr::Compare(op, Box::new(left), Box::new(right)))
            }
            _ => Ok(left),
        }
    }

    fn concat(&mut self) -> Result<Expr, String> {
        let mut left = self.additive()?;
        loop {
            let operand = match self.peek() {
                Token::Num(_) | Token::Str(_) => true,
                Token::Name(n) => n != "in",
                Token::Op(op) => matches!(*op, "$" | "(" | "++" | "--"),
                _ => false,
            };
            if !operand {
                return Ok(left);
            }
            left = Expr::Concat(Box::new(left), Box::new(self.additive()?));
        }
    }

    fn additive(&mut self) -> Result<Expr, String> {
        let mut left = self.term()?;
        loop {
            let op = match self.peek() {
                Token::Op("+") => '+',
                Token::Op("-") => '-',
                _ => return Ok(left),
            };
            self.pos += 1;
            left = Expr::Math(op, Box::new(left), Box::new(self.term()?));
        }
    }

    fn term(&mut self) -> Result<Expr, String> {
        let mut left = self.unary()?;
        loop {
            let op = match self.peek() {
                Token::Op("*") => '*',
                Token::Op("/") => '/',
                Token::Op("%") => '%',
                _ => return Ok(left),
            };
            self.pos += 1;
            left = Expr::Math(op, Box::new(left), Box::new(self.unary()?));
        }
    }

    fn unary(&mut self) -> Result<Expr, String> {
        self.deeper()?;
        let e = if self.eat("!") {
            Expr::Not(Box::new(self.unary()?))
        } else if self.eat("-") {
            Expr::Neg(Box::new(self.unary()?))
        } else if self.eat("+") {
            Expr::Plus(Box::new(self.unary()?))
        } else {
            let base = self.postfix()?;
            if self.eat("^") {
                Expr::Math('^', Box::new(base), Box::new(self.unary()?))
            } else {
                base
            }
        };
        self.depth -= 1;
        Ok(e)
    }

    fn postfix(&mut self) -> Result<Expr, String> {
        let by = |p: &mut Self| {
            if p.eat("++") {
                Some(1.0)
            } else if p.eat("--") {
                Some(-1.0)
            } else {
                None
            }
        };
        if let Some(n) = by(self) {
            let target = self.primary()?;
            return Ok(Expr::Step(Box::new(target), n, true));
        }
        let e = self.primary()?;
        if matches!(e, Expr::Var(_) | Expr::Index(..) | Expr::Field(_))
            && let Some(n) = by(self)
        {
            return Ok(Expr::Step(Box::new(e), n, false));
        }
        Ok(e)
    }

    fn primary(&mut self) -> Result<Expr, String> {
        Ok(match self.next() {
            Token::Num(n) => Expr::Num(n),
            Token::Str(s) => Expr::Str(s),
            Token::Regex(r) => Expr::Regex(regex(&r)?),
            Token::Op("(") => {
                let mut list = vec![self.expr(false)?];
                while self.eat(",") {
                    list.push(self.expr(false)?);
                }
                self.expect(")")?;
                match list.len() {
                    1 => list.pop().unwrap_or(Expr::Num(0.0)),
                    _ => Expr::List(list),
                }
            }
            Token::Op("$") => {
                self.deeper()?;
                let index = self.primary()?;
                self.depth -= 1;
                Expr::Field(Box::new(index))
            }
            Token::Name(name) => return self.name(name),
            _ => return Err(syntax("unexpected token")),
        })
    }

    fn name(&mut self, name: String) -> Result<Expr, String> {
        if name == "system" {
            return Err("awk: system()은 지원하지 않아요.\n  → 이 터미널은 실제 프로세스를 띄우지 않아요. 명령은 따로 쳐 주세요.\n".into());
        }
        if MISSING.contains(&name.as_str()) {
            return Err(soon(&format!("{name} 는(은)")));
        }
        if let Some(&(_, min, max)) = FUNCTIONS.iter().find(|f| f.0 == name) {
            let mut args = Vec::new();
            if self.eat("(") {
                if !self.eat(")") {
                    args.push(self.expr(false)?);
                    while self.eat(",") {
                        args.push(self.expr(false)?);
                    }
                    self.expect(")")?;
                }
            } else if name != "length" {
                return Err(syntax(&format!("{name}( ) 처럼 써 주세요")));
            }
            if args.len() < min || args.len() > max {
                return Err(syntax(&format!("{name}: 인자 수가 맞지 않아요")));
            }
            if name == "split" && !matches!(args.get(1), Some(Expr::Var(_))) {
                return Err(syntax("split의 둘째 인자는 배열 이름이에요"));
            }
            return Ok(Expr::Call(name, args));
        }
        if matches!(
            name.as_str(),
            "BEGIN" | "END" | "if" | "else" | "for" | "print" | "printf"
        ) {
            return Err(syntax(&format!("unexpected `{name}'")));
        }
        if self.is("(") && matches!(self.peek_at(1), Token::Op(")")) {
            return Err(format!(
                "awk: function `{name}' not defined\n  → 없는 함수예요.\n"
            ));
        }
        if !self.eat("[") {
            return Ok(Expr::Var(name));
        }
        let index = self.expr(false)?;
        if self.is(",") {
            return Err(soon("a[x,y] 같은 여러 겹 배열은"));
        }
        self.expect("]")?;
        Ok(Expr::Index(name, Box::new(index)))
    }
}

fn regex(pattern: &str) -> Result<Regex, String> {
    compile(pattern, true, false)
        .map_err(|e| format!("awk: invalid regexp: {e}\n  → /정규식/ 을 확인해 주세요.\n"))
}

#[derive(Default)]
struct Array {
    order: Vec<String>,
    map: HashMap<String, Value>,
}

enum Flow {
    Go,
    Next,
    Exit,
}

#[derive(Default)]
struct Awk {
    vars: HashMap<String, Value>,
    arrays: HashMap<String, Array>,
    line: String,
    fields: Vec<String>,
    out: String,
    regexes: HashMap<String, Regex>,
    work: usize,
    entries: usize,
    max_output: usize,
    code: i32,
}

impl Awk {
    fn spend(&mut self, amount: usize) -> Result<(), String> {
        self.work += amount;
        if self.work > MAX_WORK {
            return Err(
                "awk: 계산이 너무 오래 걸려 멈췄어요.\n  → 반복 범위를 줄여 주세요.\n".into(),
            );
        }
        Ok(())
    }

    fn string(&mut self, s: String) -> Result<Value, String> {
        if s.len() > MAX_STRING {
            return Err("awk: 글이 너무 길어졌어요.\n  → 반복을 줄여 주세요.\n".into());
        }
        self.spend(s.len() / 32)?;
        Ok(Value::Str(s))
    }

    fn var(&self, name: &str) -> String {
        self.vars.get(name).map(Value::text).unwrap_or_default()
    }

    fn split(&mut self, text: &str, fs: &str) -> Result<Vec<String>, String> {
        self.spend(text.len() / 32)?;
        let mut chars = fs.chars();
        Ok(match (chars.next(), chars.next()) {
            (Some(' '), None) => text
                .split([' ', '\t', '\n'])
                .filter(|f| !f.is_empty())
                .map(str::to_string)
                .collect(),
            _ if text.is_empty() => Vec::new(),
            (Some(c), None) => text.split(c).map(str::to_string).collect(),
            (None, _) => text.chars().map(String::from).collect(),
            _ => {
                let re = self.compiled(fs)?;
                re.split(text).map(str::to_string).collect()
            }
        })
    }

    fn compiled(&mut self, pattern: &str) -> Result<Regex, String> {
        if let Some(re) = self.regexes.get(pattern) {
            return Ok(re.clone());
        }
        self.spend(2000)?;
        let re = regex(pattern)?;
        self.regexes.insert(pattern.to_string(), re.clone());
        Ok(re)
    }

    fn set_line(&mut self, line: String) -> Result<(), String> {
        let fs = self.var("FS");
        self.fields = self.split(&line, &fs)?;
        self.line = line;
        Ok(())
    }

    fn rebuild(&mut self) -> Result<(), String> {
        let line = self.fields.join(&self.var("OFS"));
        if line.len() > MAX_STRING {
            return Err("awk: 글이 너무 길어졌어요.\n".into());
        }
        self.spend(line.len() / 32)?;
        self.line = line;
        Ok(())
    }

    fn field_index(&mut self, e: &Expr) -> Result<usize, String> {
        let n = self.eval(e)?.num();
        if n < 0.0 || n > MAX_FIELD as f64 {
            return Err(format!(
                "awk: fatal: attempt to access field {}\n  → 칸 번호는 0부터 {MAX_FIELD}까지예요.\n",
                number_text(n)
            ));
        }
        Ok(n as usize)
    }

    fn array(&mut self, name: &str) -> Result<&mut Array, String> {
        if self.vars.contains_key(name) {
            return Err(format!(
                "awk: fatal: attempt to use scalar `{name}' as an array\n  → 같은 이름을 변수와 배열로 함께 쓸 수 없어요.\n"
            ));
        }
        Ok(self.arrays.entry(name.to_string()).or_default())
    }

    fn put(&mut self, name: &str, key: String, value: Value) -> Result<(), String> {
        let full = self.entries >= MAX_ENTRIES;
        let array = self.array(name)?;
        if !array.map.contains_key(&key) {
            if full {
                return Err("awk: 배열이 너무 커졌어요.\n".into());
            }
            array.order.push(key.clone());
            array.map.insert(key, value);
            self.entries += 1;
        } else {
            array.map.insert(key, value);
        }
        Ok(())
    }

    /// 대입할 자리의 지금 값과, 새 값을 넣는 일. 배열 첨자와 칸 번호는 한 번만 계산한다.
    fn update(
        &mut self,
        target: &Expr,
        change: impl FnOnce(&mut Self, Value) -> Result<Value, String>,
    ) -> Result<(Value, Value), String> {
        match target {
            Expr::Var(name) => {
                let old = self.scalar(name)?;
                let new = change(self, old.clone())?;
                self.vars.insert(name.clone(), new.clone());
                if name == "NF" {
                    let n = (new.num().max(0.0) as usize).min(MAX_FIELD);
                    self.fields.resize(n, String::new());
                    self.rebuild()?;
                }
                Ok((old, new))
            }
            Expr::Index(name, index) => {
                let key = self.eval(index)?.text();
                let old = self
                    .array(name)?
                    .map
                    .get(&key)
                    .cloned()
                    .unwrap_or(Value::Nil);
                let new = change(self, old.clone())?;
                self.put(name, key, new.clone())?;
                Ok((old, new))
            }
            Expr::Field(index) => {
                let n = self.field_index(index)?;
                let old = self.field(n);
                let new = change(self, old.clone())?;
                if n == 0 {
                    self.set_line(new.text())?;
                } else {
                    if n > self.fields.len() {
                        self.fields.resize(n, String::new());
                    }
                    self.fields[n - 1] = new.text();
                    self.rebuild()?;
                }
                Ok((old, new))
            }
            _ => Err(syntax("대입할 수 없는 곳이에요")),
        }
    }

    fn field(&self, n: usize) -> Value {
        match n {
            0 => Value::Input(self.line.clone()),
            n => self
                .fields
                .get(n - 1)
                .map_or_else(|| Value::Str(String::new()), |f| Value::Input(f.clone())),
        }
    }

    fn scalar(&self, name: &str) -> Result<Value, String> {
        if name == "NF" {
            return Ok(Value::Num(self.fields.len() as f64));
        }
        if self.arrays.contains_key(name) {
            return Err(format!(
                "awk: fatal: attempt to use array `{name}' in a scalar context\n  → 배열은 for (k in {name}) 로 하나씩 꺼내요.\n"
            ));
        }
        Ok(self.vars.get(name).cloned().unwrap_or(Value::Nil))
    }

    fn math(&self, op: char, a: f64, b: f64) -> Result<Value, String> {
        if b == 0.0 && matches!(op, '/' | '%') {
            return Err(
                "awk: fatal: division by zero attempted\n  → 0으로 나눌 수 없어요.\n".into(),
            );
        }
        Ok(Value::Num(match op {
            '+' => a + b,
            '-' => a - b,
            '*' => a * b,
            '/' => a / b,
            '%' => a % b,
            _ => a.powf(b),
        }))
    }

    fn matches(&mut self, text: &str, pattern: &Expr) -> Result<bool, String> {
        if let Expr::Regex(re) = pattern {
            return Ok(re.is_match(text));
        }
        let pattern = self.eval(pattern)?.text();
        Ok(self.compiled(&pattern)?.is_match(text))
    }

    fn eval(&mut self, e: &Expr) -> Result<Value, String> {
        Ok(match e {
            Expr::Num(n) => Value::Num(*n),
            Expr::Str(s) => Value::Str(s.clone()),
            Expr::Regex(re) => Value::Num(f64::from(u8::from(re.is_match(&self.line)))),
            Expr::Field(index) => {
                let n = self.field_index(index)?;
                self.field(n)
            }
            Expr::Var(name) => self.scalar(name)?,
            Expr::Index(name, index) => {
                let key = self.eval(index)?.text();
                // awk는 읽기만 해도 원소가 생긴다.
                if !self.array(name)?.map.contains_key(&key) {
                    self.put(name, key.clone(), Value::Nil)?;
                }
                self.array(name)?
                    .map
                    .get(&key)
                    .cloned()
                    .unwrap_or(Value::Nil)
            }
            Expr::List(_) => return Err(syntax("괄호 안의 , 는 print에서만 써요")),
            Expr::Assign(target, op, value) => {
                let value = self.eval(value)?;
                let op = *op;
                self.update(target, |awk, old| match op {
                    Some(op) => awk.math(op, old.num(), value.num()),
                    None => Ok(value),
                })?
                .1
            }
            Expr::Step(target, by, before) => {
                let (old, new) = self.update(target, |_, old| Ok(Value::Num(old.num() + by)))?;
                if *before { new } else { Value::Num(old.num()) }
            }
            Expr::Neg(a) => Value::Num(-self.eval(a)?.num()),
            Expr::Plus(a) => Value::Num(self.eval(a)?.num()),
            Expr::Not(a) => Value::Num(f64::from(u8::from(!self.eval(a)?.truth()))),
            Expr::Math(op, a, b) => {
                let (a, b) = (self.eval(a)?.num(), self.eval(b)?.num());
                self.math(*op, a, b)?
            }
            Expr::Concat(a, b) => {
                let text = self.eval(a)?.text() + &self.eval(b)?.text();
                self.string(text)?
            }
            Expr::Compare(op, a, b) => {
                let (a, b) = (self.eval(a)?, self.eval(b)?);
                let order = compare(&a, &b);
                let truth = match *op {
                    "<" => order.is_lt(),
                    "<=" => order.is_le(),
                    "==" => order.is_eq(),
                    "!=" => order.is_ne(),
                    ">=" => order.is_ge(),
                    _ => order.is_gt(),
                };
                Value::Num(f64::from(u8::from(truth)))
            }
            Expr::Match(a, pattern, negate) => {
                let text = self.eval(a)?.text();
                let hit = self.matches(&text, pattern)?;
                Value::Num(f64::from(u8::from(hit != *negate)))
            }
            Expr::And(a, b) => {
                let truth = self.eval(a)?.truth() && self.eval(b)?.truth();
                Value::Num(f64::from(u8::from(truth)))
            }
            Expr::Or(a, b) => {
                let truth = self.eval(a)?.truth() || self.eval(b)?.truth();
                Value::Num(f64::from(u8::from(truth)))
            }
            Expr::In(key, array) => {
                let key = self.eval(key)?.text();
                let found = self
                    .arrays
                    .get(array)
                    .is_some_and(|a| a.map.contains_key(&key));
                Value::Num(f64::from(u8::from(found)))
            }
            Expr::Cond(c, a, b) => {
                if self.eval(c)?.truth() {
                    self.eval(a)?
                } else {
                    self.eval(b)?
                }
            }
            Expr::Call(name, args) => self.call(name, args)?,
        })
    }

    fn call(&mut self, name: &str, args: &[Expr]) -> Result<Value, String> {
        if name == "length" {
            let count = match args.first() {
                None => self.line.chars().count(),
                Some(Expr::Var(a)) if self.arrays.contains_key(a) => self.arrays[a].order.len(),
                Some(e) => self.eval(e)?.text().chars().count(),
            };
            return Ok(Value::Num(count as f64));
        }
        if name == "split" {
            let text = self.eval(&args[0])?.text();
            let fs = match args.get(2) {
                Some(Expr::Regex(re)) => {
                    let pattern = re.as_str().to_string();
                    self.regexes.insert(pattern.clone(), re.clone());
                    pattern
                }
                Some(e) => self.eval(e)?.text(),
                None => self.var("FS"),
            };
            let parts = self.split(&text, &fs)?;
            let Expr::Var(array) = &args[1] else {
                return Err(syntax("split의 둘째 인자는 배열 이름이에요"));
            };
            let old = self.array(array).map(std::mem::take)?;
            self.entries -= old.order.len();
            let count = parts.len();
            for (i, part) in parts.into_iter().enumerate() {
                self.put(array, (i + 1).to_string(), Value::Input(part))?;
            }
            return Ok(Value::Num(count as f64));
        }
        let mut values = Vec::new();
        for a in args {
            values.push(self.eval(a)?);
        }
        let text = |i: usize| values.get(i).map(Value::text).unwrap_or_default();
        Ok(match name {
            "substr" => {
                let start = (values[1].num() as i64).max(1) as usize;
                let take = values
                    .get(2)
                    .map_or(usize::MAX, |n| n.num().max(0.0) as usize);
                let part = text(0).chars().skip(start - 1).take(take).collect();
                self.string(part)?
            }
            "index" => {
                let (s, t) = (text(0), text(1));
                let at = s.find(&t).filter(|_| !t.is_empty());
                Value::Num(at.map_or(0, |i| s[..i].chars().count() + 1) as f64)
            }
            "toupper" => self.string(text(0).to_uppercase())?,
            "tolower" => self.string(text(0).to_lowercase())?,
            "int" => Value::Num(values[0].num().trunc()),
            _ => {
                let formatted = self.format(&values)?;
                self.string(formatted)?
            }
        })
    }

    /// `printf`, `sprintf`: 첫 값이 형식.
    fn format(&mut self, values: &[Value]) -> Result<String, String> {
        let format: Vec<char> = values
            .first()
            .map(Value::text)
            .unwrap_or_default()
            .chars()
            .collect();
        let mut rest = values.iter().skip(1);
        let mut next = || {
            rest.next().ok_or_else(|| {
                "awk: fatal: not enough arguments to satisfy format string\n  → %의 수만큼 값을 적어 주세요.\n"
                    .to_string()
            })
        };
        let (mut out, mut i) = (String::new(), 0);
        while i < format.len() {
            let c = format[i];
            i += 1;
            if c != '%' {
                out.push(c);
                continue;
            }
            let mut span = |set: &dyn Fn(char) -> bool| {
                let from = i;
                while format.get(i).is_some_and(|c| set(*c)) {
                    i += 1;
                }
                format[from..i].iter().collect::<String>()
            };
            let flags = span(&|c| "-+ 0#".contains(c));
            let mut width = span(&|c| c.is_ascii_digit() || c == '*');
            let dot = span(&|c| c == '.');
            let precision = span(&|c| c.is_ascii_digit());
            let conversion = format.get(i).copied().unwrap_or(' ');
            i += 1;
            if conversion == '%' {
                out.push('%');
                continue;
            }
            if width == "*" {
                width = number_text(next()?.num());
            }
            let left = flags.contains('-') || width.starts_with('-');
            let width: usize = width.trim_start_matches('-').parse().unwrap_or(0).min(4096);
            let precision = (!dot.is_empty()).then(|| precision.parse().unwrap_or(0).min(100));
            let sign = |n: f64| {
                if n >= 0.0 && flags.contains('+') {
                    "+"
                } else {
                    ""
                }
            };
            let body = match conversion {
                's' => {
                    let v = next()?.text();
                    match precision {
                        Some(n) => v.chars().take(n).collect(),
                        None => v,
                    }
                }
                'c' => match next()? {
                    Value::Num(n) => char::from_u32(*n as u32)
                        .map(String::from)
                        .unwrap_or_default(),
                    v => v.text().chars().take(1).collect(),
                },
                'd' | 'i' => {
                    let n = next()?.num().trunc();
                    format!("{}{}", sign(n), number_text(n))
                }
                'x' => format!("{:x}", next()?.num() as i64),
                'X' => format!("{:X}", next()?.num() as i64),
                'o' => format!("{:o}", next()?.num() as i64),
                'f' | 'F' => {
                    let n = next()?.num();
                    format!("{}{n:.*}", sign(n), precision.unwrap_or(6))
                }
                'e' => {
                    let n = next()?.num();
                    let (mantissa, exp) = exponential(n, precision.unwrap_or(6));
                    let s = if exp < 0 { '-' } else { '+' };
                    format!("{}{mantissa}e{s}{:02}", sign(n), exp.abs())
                }
                'g' => {
                    let n = next()?.num();
                    format!("{}{}", sign(n), general(n, precision.unwrap_or(6)))
                }
                other => {
                    return Err(format!(
                        "awk: printf: `%{other}'는 아직 없어요.\n  → %s %d %f %e %g %x %o %c %% 만 돼요.\n"
                    ));
                }
            };
            let pad = width.saturating_sub(body.chars().count());
            if left {
                out.push_str(&body);
                out.extend(std::iter::repeat_n(' ', pad));
            } else if flags.contains('0') && !"sc".contains(conversion) {
                let sign = usize::from(body.starts_with(['-', '+']));
                out.push_str(&body[..sign]);
                out.extend(std::iter::repeat_n('0', pad));
                out.push_str(&body[sign..]);
            } else {
                out.extend(std::iter::repeat_n(' ', pad));
                out.push_str(&body);
            }
            if out.len() > MAX_STRING {
                break;
            }
        }
        Ok(out)
    }

    fn values(&mut self, args: &[Expr]) -> Result<Vec<Value>, String> {
        args.iter().map(|a| self.eval(a)).collect()
    }

    fn run(&mut self, s: &Stmt) -> Result<Flow, String> {
        self.spend(1)?;
        if self.out.len() > self.max_output {
            return Ok(Flow::Exit);
        }
        match s {
            Stmt::Print(args) => {
                let text = if args.is_empty() {
                    self.line.clone()
                } else {
                    let values = self.values(args)?;
                    let texts: Vec<String> = values.iter().map(Value::text).collect();
                    texts.join(&self.var("OFS"))
                };
                self.spend(text.len() / 32)?;
                let end = self.var("ORS");
                self.out.push_str(&text);
                self.out.push_str(&end);
            }
            Stmt::Printf(args) => {
                let values = self.values(args)?;
                let text = self.format(&values)?;
                self.spend(text.len() / 32)?;
                self.out.push_str(&text);
            }
            Stmt::Expr(e) => {
                self.eval(e)?;
            }
            Stmt::Block(body) => {
                for s in body {
                    match self.run(s)? {
                        Flow::Go => {}
                        other => return Ok(other),
                    }
                }
            }
            Stmt::If(cond, then, other) => {
                if self.eval(cond)?.truth() {
                    return self.run(then);
                }
                if let Some(other) = other {
                    return self.run(other);
                }
            }
            Stmt::For(init, cond, step, body) => {
                if let Some(init) = init {
                    self.run(init)?;
                }
                loop {
                    self.spend(1)?;
                    if let Some(cond) = cond
                        && !self.eval(cond)?.truth()
                    {
                        break;
                    }
                    match self.run(body)? {
                        Flow::Go => {}
                        other => return Ok(other),
                    }
                    if let Some(step) = step {
                        self.run(step)?;
                    }
                }
            }
            Stmt::ForIn(key, array, body) => {
                let keys = self
                    .arrays
                    .get(array)
                    .map(|a| a.order.clone())
                    .unwrap_or_default();
                for k in keys {
                    self.vars.insert(key.clone(), Value::Input(k));
                    match self.run(body)? {
                        Flow::Go => {}
                        other => return Ok(other),
                    }
                }
            }
            Stmt::Next => return Ok(Flow::Next),
            Stmt::Exit(code) => {
                if let Some(code) = code {
                    self.code = self.eval(code)?.num() as i32 & 255;
                }
                return Ok(Flow::Exit);
            }
        }
        Ok(Flow::Go)
    }

    fn selected(&mut self, rule: &mut Rule) -> Result<bool, String> {
        self.spend(1)?;
        Ok(match &rule.pattern {
            Pattern::Always => true,
            Pattern::When(e) => self.eval(e)?.truth(),
            Pattern::Range(from, to) => {
                if !rule.open && !self.eval(from)?.truth() {
                    false
                } else {
                    rule.open = !self.eval(to)?.truth();
                    true
                }
            }
        })
    }

    fn execute(
        &mut self,
        program: &mut Program,
        inputs: &[(String, String)],
    ) -> Result<(), String> {
        let mut exited = false;
        for s in &program.begin {
            if matches!(self.run(s)?, Flow::Exit) {
                exited = true;
                break;
            }
        }
        let mut nr = 0;
        'all: for (name, text) in inputs {
            if exited {
                break;
            }
            self.vars
                .insert("FILENAME".into(), Value::Str(name.clone()));
            let lines = text.strip_suffix('\n').unwrap_or(text);
            if text.is_empty() {
                continue;
            }
            for (i, line) in lines.split('\n').enumerate() {
                nr += 1;
                self.vars.insert("NR".into(), Value::Num(nr as f64));
                self.vars.insert("FNR".into(), Value::Num((i + 1) as f64));
                self.set_line(line.to_string())?;
                for rule in &mut program.rules {
                    if !self.selected(rule)? {
                        continue;
                    }
                    let flow = match &rule.body {
                        Some(body) => self.run(body)?,
                        None => self.run(&Stmt::Print(Vec::new()))?,
                    };
                    match flow {
                        Flow::Go => {}
                        Flow::Next => break,
                        Flow::Exit => break 'all,
                    }
                }
                if self.out.len() > self.max_output {
                    break 'all;
                }
            }
        }
        for s in &program.end {
            if matches!(self.run(s)?, Flow::Exit) {
                break;
            }
        }
        Ok(())
    }
}

impl Session {
    pub(crate) fn cmd_awk(&self, args: &[String], stdin: Option<&str>) -> CmdOut {
        let (mut assigns, mut rest) = (Vec::new(), args);
        while let Some((a, tail)) = rest.split_first() {
            if a == "--" {
                rest = tail;
                break;
            }
            if !a.starts_with('-') || a.len() < 2 {
                break;
            }
            rest = tail;
            let (flag, attached) = a.split_at(2);
            if !matches!(flag, "-F" | "-v") {
                return CmdOut::fail(crate::opts::unsupported_opt("awk", a, "Fv"), 2);
            }
            let value = if attached.is_empty() {
                let Some((v, tail)) = rest.split_first() else {
                    return CmdOut::fail(
                        format!("awk: option requires an argument -- '{}'\n", &flag[1..]),
                        2,
                    );
                };
                rest = tail;
                v.as_str()
            } else {
                attached
            };
            if flag == "-F" {
                assigns.push(("FS".to_string(), unescape(value).0));
                continue;
            }
            match value.split_once('=').filter(|(n, _)| is_name(n)) {
                Some((n, v)) => assigns.push((n.to_string(), unescape(v).0)),
                None => {
                    return CmdOut::fail(
                        format!(
                            "awk: `{value}' is not a legal variable assignment\n  → -v 이름=값 꼴로 적어요.\n"
                        ),
                        2,
                    );
                }
            }
        }
        let Some((source, operands)) = rest.split_first() else {
            return CmdOut::fail(
                "Usage: awk [-F 구분자] [-v 이름=값] 'program' [file ...]\n  → 예: awk '{print $1}' access.log\n".into(),
                2,
            );
        };
        if source.len() > MAX_PROGRAM {
            return CmdOut::fail("awk: 프로그램이 너무 길어요.\n".into(), 2);
        }
        let parsed = lex(source).and_then(|tokens| {
            Parser {
                tokens,
                pos: 0,
                depth: 0,
            }
            .program()
        });
        let mut program = match parsed {
            Ok(p) => p,
            Err(e) => return CmdOut::fail(e, 2),
        };
        let mut awk = Awk {
            max_output: self.limits.max_output,
            ..Awk::default()
        };
        for (name, value) in [("FS", " "), ("OFS", " "), ("ORS", "\n")] {
            awk.vars.insert(name.into(), Value::Str(value.into()));
        }
        for (name, value) in assigns {
            awk.vars.insert(name, Value::Input(value));
        }
        let mut files = Vec::new();
        for operand in operands {
            match operand.split_once('=').filter(|(n, _)| is_name(n)) {
                Some((n, v)) => {
                    awk.vars.insert(n.into(), Value::Input(unescape(v).0));
                }
                None => files.push(operand.clone()),
            }
        }
        let mut err = String::new();
        let mut inputs = Vec::new();
        // BEGIN만 있으면 입력을 읽지 않는다.
        if !program.rules.is_empty() || !program.end.is_empty() {
            if files.is_empty() {
                match stdin {
                    Some(s) => inputs.push(("-".to_string(), s.to_string())),
                    None => {
                        return CmdOut::fail(
                            "awk: 파일 이름을 적어 주세요. 예: awk '{print $1}' access.log\n"
                                .into(),
                            2,
                        );
                    }
                }
            }
            let cred = self.cred();
            for name in &files {
                if name == "-" {
                    inputs.push((name.clone(), stdin.unwrap_or_default().to_string()));
                    continue;
                }
                match self.path(name).and_then(|p| self.fs.read(&p, &cred)) {
                    Ok(t) => inputs.push((name.clone(), t.to_string())),
                    Err(e) => {
                        err = errline(
                            "awk",
                            &format!("fatal: cannot open file `{name}' for reading"),
                            &e,
                        );
                        break;
                    }
                }
            }
        }
        if !err.is_empty() {
            return CmdOut::fail(err, 2);
        }
        let failed = awk.execute(&mut program, &inputs).err();
        CmdOut {
            out: awk.out,
            code: if failed.is_some() { 2 } else { awk.code },
            err: failed.unwrap_or_default(),
            clear: false,
        }
    }
}
