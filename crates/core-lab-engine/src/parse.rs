//! 셸 한 줄 파서: 따옴표, 이스케이프, 주석, 중괄호 `{a,b}` `{1..5}`, 변수, 명령 치환, 파이프,
//! 리다이렉트, `&&` `||` `;`. 변수와 명령 치환은 실행할 때 펼쳐야 해서 낱말을 조각으로 돌려준다.
//! 그 밖의 문법은 친절한 안내로 거절한다.

use std::collections::BTreeMap;
use std::sync::{Arc, OnceLock};

/// 낱말 한 조각. `quoted`면 낱말 나누기·와일드카드를 하지 않는다.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Part {
    Text {
        text: String,
        quoted: bool,
    },
    Var {
        name: String,
        quoted: bool,
        op: VarOp,
    },
    /// `$( )`, 백틱.
    Sub {
        list: Script,
        quoted: bool,
    },
    /// `$(( ))`
    Arith {
        expr: String,
        quoted: bool,
    },
    /// 낱말 맨 앞의 `~`, `~이름`.
    Home(String),
}

/// `${이름…}`의 이름 뒤.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VarOp {
    Get,
    /// `${#name}`: 값의 글자 수.
    Length,
    /// `:-` `-` `:=` `=` `:+` `+`
    Or {
        kind: char,
        colon: bool,
        word: Word,
    },
    /// `#` `##` `%` `%%`
    Trim {
        suffix: bool,
        longest: bool,
        word: Word,
    },
}

pub type Word = Vec<Part>;
pub type Script = Vec<Pipeline>;

/// 와일드카드를 맞출 글자들: (글자, 따옴표 없는 `*` `?` `[`인가).
pub type Pattern = Vec<(char, bool)>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Redirect {
    /// `>`, `>>`. `out`은 1번(표준 출력), `err`는 2번(오류).
    File {
        out: bool,
        err: bool,
        append: bool,
        target: Word,
    },
    /// `< 파일`
    Input(Word),
    /// `<<< 글`
    Text(Word),
    /// `<< 끝말`. 본문은 그 줄이 끝난 뒤에야 읽힌다.
    Here(Arc<OnceLock<Word>>),
    /// `2>&1`, `>&2`: `from`을 `to`가 가는 곳으로.
    Dup { from: u8, to: u8 },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Assign {
    pub name: String,
    pub append: bool,
    pub value: Word,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Stage {
    /// 명령 앞의 `이름=값`.
    pub assigns: Vec<Assign>,
    pub words: Vec<Word>,
    pub redirects: Vec<Redirect>,
    /// `if`, `for`, `( )` 같은 복합 명령이면 낱말 대신 이것.
    pub compound: Option<Arc<Compound>>,
}

impl Stage {
    fn is_empty(&self) -> bool {
        self.words.is_empty()
            && self.assigns.is_empty()
            && self.redirects.is_empty()
            && self.compound.is_none()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Compound {
    If {
        arms: Vec<(Script, Script)>,
        otherwise: Script,
    },
    For {
        var: String,
        /// `in`이 없으면 `"$@"`.
        words: Option<Vec<Word>>,
        body: Script,
    },
    /// `for ((i=0; i<3; i++))`
    ForArith {
        init: String,
        cond: String,
        step: String,
        body: Script,
    },
    While {
        until: bool,
        cond: Script,
        body: Script,
    },
    Case {
        word: Word,
        arms: Vec<(Vec<Word>, Script)>,
    },
    Subshell(Script),
    Group(Script),
    /// `(( 식 ))`
    Arith(String),
    Func {
        name: String,
        body: Arc<Compound>,
    },
}

/// 앞 파이프라인과 어떻게 이어지는가.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Link {
    #[default]
    Then,
    And,
    Or,
}

/// `&&`·`||`·`;`로 나뉜 한 덩어리.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pipeline {
    pub link: Link,
    /// 앞에 `!`가 붙었다.
    pub negate: bool,
    pub stages: Vec<Stage>,
}

/// 줄이 아직 끝나지 않았다(`if …; then`, `<<EOF`). 세션이 다음 줄을 이어 받는다.
pub const INCOMPLETE: &str = "\0incomplete";

/// 중괄호 하나가 만들 수 있는 낱말 수의 상한.
const MAX_BRACE: usize = 1000;
/// `$( )` 안의 `$( )` 깊이 상한.
const MAX_DEPTH: usize = 8;
/// `if` 안의 `for` 같은 복합 명령의 깊이 상한.
const MAX_NEST: usize = 24;
/// 별명이 별명을 부르는 횟수 상한.
const MAX_ALIASES: usize = 64;

/// 중괄호를 펼치기 전의 낱말 재료.
#[derive(Debug, Clone)]
enum Atom {
    Char(char, bool),
    /// 빈 따옴표도 낱말 하나를 만든다.
    Quote,
    Part(Part),
}

fn syntax(token: &str) -> String {
    format!(
        "bash: syntax error near unexpected token `{token}'\n  → {token} 앞뒤에 명령이나 파일 이름이 빠졌어요."
    )
}

fn unterminated(what: char) -> String {
    format!(
        "bash: unexpected EOF while looking for matching `{what}'\n  → {what} 가 닫히지 않았어요."
    )
}

fn unsupported(what: &str, instead: &str) -> String {
    format!("bash: {what}: 이 실습 터미널은 아직 지원하지 않아요.\n  → {instead}")
}

pub const RESERVED: &[&str] = &[
    "if", "then", "elif", "else", "fi", "for", "while", "until", "do", "done", "case", "esac",
    "function", "select", "{", "}", "[[", "!",
];

/// `\n`, `\t`처럼 `echo -e`, `printf`, `$'…'`가 바꾸는 글자. 뒤의 `bool`은 `\c`(여기서 끝)를 만났는가.
pub fn unescape(s: &str) -> (String, bool) {
    let mut out = String::new();
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        let code = |chars: &mut std::iter::Peekable<std::str::Chars>, radix, max| {
            let mut n = None;
            for _ in 0..max {
                let Some(d) = chars.peek().and_then(|c| c.to_digit(radix)) else {
                    break;
                };
                chars.next();
                n = Some(n.unwrap_or(0) * radix + d);
            }
            n.and_then(char::from_u32)
        };
        match chars.next() {
            Some('n') => out.push('\n'),
            Some('t') => out.push('\t'),
            Some('r') => out.push('\r'),
            Some('a') => out.push('\x07'),
            Some('b') => out.push('\x08'),
            Some('f') => out.push('\x0c'),
            Some('v') => out.push('\x0b'),
            Some('e') => out.push('\x1b'),
            Some('c') => return (out, true),
            Some('\\') => out.push('\\'),
            Some('0') => out.push(code(&mut chars, 8, 3).unwrap_or('\0')),
            Some('x') => match code(&mut chars, 16, 2) {
                Some(c) => out.push(c),
                None => out.push_str("\\x"),
            },
            other => {
                out.push('\\');
                out.extend(other);
            }
        }
    }
    (out, false)
}

struct Lexer<'a> {
    chars: Vec<char>,
    pos: usize,
    /// `$( )`의 깊이와 복합 명령의 깊이.
    depth: usize,
    nest: usize,
    aliases: &'a BTreeMap<String, String>,
    /// 지금 펼치는 중인 별명: (이름, 펼친 글 뒤에 남은 글자 수).
    expanding: Vec<(String, usize)>,
    spliced: usize,
    /// 본문을 기다리는 `<<`: (끝말, 앞 탭 떼기, 끝말에 따옴표, 본문 자리).
    heredocs: Vec<(String, bool, bool, Arc<OnceLock<Word>>)>,
}

/// 한 목록(줄 전체, `$( )` 안, `then`과 `fi` 사이…)을 읽는 동안의 상태.
#[derive(Default)]
struct List {
    pipelines: Script,
    stages: Vec<Stage>,
    stage: Stage,
    link: Link,
    negate: bool,
    word: Vec<Atom>,
    /// 리다이렉트 기호를 만났고 대상 낱말을 기다린다.
    pending: Option<Pending>,
}

enum Pending {
    File { out: bool, err: bool, append: bool },
    Input,
    Text,
}

impl List {
    fn end_stage(&mut self, token: &str) -> Result<(), String> {
        if self.pending.is_some() || self.stage.is_empty() {
            return Err(syntax(token));
        }
        self.stages.push(std::mem::take(&mut self.stage));
        Ok(())
    }

    fn end_pipeline(&mut self, token: &str, next: Link) -> Result<(), String> {
        self.end_stage(token)?;
        let stages = std::mem::take(&mut self.stages);
        self.pipelines.push(Pipeline {
            link: self.link,
            negate: std::mem::take(&mut self.negate),
            stages,
        });
        self.link = next;
        Ok(())
    }

    /// 새 명령이 시작될 자리인데 아직 아무것도 없다.
    fn idle(&self) -> bool {
        self.stage.is_empty() && self.stages.is_empty() && self.pending.is_none() && !self.negate
    }

    fn finish(mut self, token: &str) -> Result<Script, String> {
        // 빈 줄이거나 `;`로 끝난 줄.
        if self.idle() && self.link == Link::Then {
            return Ok(self.pipelines);
        }
        self.end_pipeline(token, Link::Then)?;
        Ok(self.pipelines)
    }

    /// `>` 앞에 붙은 `1`, `2`를 파일 번호로 읽는다.
    fn take_fd(&mut self) -> Option<u8> {
        let fd = match self.word.as_slice() {
            [Atom::Char(c @ ('0'..='9'), false)] => c.to_digit(10).map(|d| d as u8),
            _ => None,
        };
        if fd.is_some() {
            self.word.clear();
        }
        fd
    }
}

/// 낱말을 끝내는 글자.
fn delimits(c: char) -> bool {
    " \t\n|;&<>()".contains(c)
}

impl Lexer<'_> {
    fn peek(&self) -> Option<char> {
        self.chars.get(self.pos).copied()
    }

    fn next(&mut self) -> Option<char> {
        let c = self.peek();
        self.pos += usize::from(c.is_some());
        c
    }

    fn eat(&mut self, c: char) -> bool {
        let hit = self.peek() == Some(c);
        self.pos += usize::from(hit);
        hit
    }

    fn blanks(&mut self, newlines: bool) {
        while let Some(c) = self.peek() {
            match c {
                ' ' | '\t' => self.pos += 1,
                '\n' if newlines => self.pos += 1,
                '#' => {
                    while self.peek().is_some_and(|c| c != '\n') {
                        self.pos += 1;
                    }
                }
                _ => return,
            }
        }
    }

    /// 지금 자리에 따옴표 없는 낱말 `word`가 있는가.
    fn at_word(&self, word: &str) -> bool {
        let n = word.chars().count();
        self.chars[self.pos..]
            .iter()
            .take(n)
            .copied()
            .eq(word.chars())
            && self.chars.get(self.pos + n).is_none_or(|c| delimits(*c))
    }

    /// 낱말의 글자 하나(따옴표, `\`, `$`, 백틱 포함)를 읽어 붙인다.
    fn word_char(&mut self, c: char, word: &mut Vec<Atom>) -> Result<(), String> {
        match c {
            '\'' => {
                word.push(Atom::Quote);
                loop {
                    match self.next() {
                        Some('\'') => break,
                        Some(ch) => word.push(Atom::Char(ch, true)),
                        None => return Err(unterminated('\'')),
                    }
                }
            }
            '"' => self.double(word)?,
            '\\' => match self.next() {
                Some('\n') => {}
                ch => word.push(Atom::Char(ch.unwrap_or('\\'), true)),
            },
            '$' => self.dollar(word, false)?,
            '`' => {
                let list = self.backtick()?;
                word.push(Atom::Part(Part::Sub {
                    list,
                    quoted: false,
                }));
            }
            ch => word.push(Atom::Char(ch, false)),
        }
        Ok(())
    }

    /// 낱말을 끝낸다. 명령 자리의 예약어였으면 돌려준다.
    fn end_word(&mut self, l: &mut List) -> Result<Option<String>, String> {
        if l.word.is_empty() {
            return Ok(None);
        }
        let atoms = std::mem::take(&mut l.word);
        if let Some(pending) = l.pending.take() {
            let mut words = braces(&atoms)?;
            if words.len() != 1 {
                return Err(
                    "bash: ambiguous redirect\n  → > 뒤에는 파일 이름 하나만 적어 주세요.".into(),
                );
            }
            let target = to_word(&words.remove(0));
            l.stage.redirects.push(match pending {
                Pending::File { out, err, append } => Redirect::File {
                    out,
                    err,
                    append,
                    target,
                },
                Pending::Input => Redirect::Input(target),
                Pending::Text => Redirect::Text(target),
            });
            return Ok(None);
        }
        let bare: Option<String> = atoms.iter().map(bare).collect();
        if l.stage.compound.is_some() {
            // `done`, `fi` 뒤에는 리다이렉트나 닫는 말만 온다.
            return match bare {
                Some(w) if RESERVED.contains(&w.as_str()) => {
                    l.end_pipeline(&w, Link::Then)?;
                    Ok(Some(w))
                }
                w => Err(syntax(w.as_deref().unwrap_or("word"))),
            };
        }
        if l.stage.words.is_empty() {
            if let Some(a) = assignment(&atoms) {
                l.stage.assigns.push(a);
                return Ok(None);
            }
            if let Some(w) = &bare {
                if RESERVED.contains(&w.as_str()) && l.stage.is_empty() {
                    return Ok(bare);
                }
                let left = self.chars.len() - self.pos;
                self.expanding.retain(|(_, after)| left >= *after);
                if let Some(text) = self.aliases.get(w)
                    && !self.expanding.iter().any(|(name, _)| name == w)
                {
                    self.spliced += 1;
                    if self.spliced > MAX_ALIASES || self.chars.len() > 16 * 1024 {
                        return Err(unsupported("alias", "별명이 너무 많이 펼쳐졌어요."));
                    }
                    self.chars.splice(self.pos..self.pos, text.chars());
                    self.expanding.push((w.clone(), left));
                    return Ok(None);
                }
            }
        }
        for w in braces(&atoms)? {
            // `export a=~/x`처럼 인자가 대입 꼴이면 `=` 뒤의 `~`도 바꾼다.
            l.stage.words.push(to_word(&w));
        }
        Ok(None)
    }

    /// `until`에 든 닫는 말(`fi`, `done`, `)`…)까지 읽는다. 비어 있으면 끝까지.
    fn list(&mut self, until: &[&str]) -> Result<(Script, String), String> {
        let mut l = List::default();
        loop {
            let Some(c) = self.peek() else {
                if let Some(kw) = self.end_word(&mut l)? {
                    if let Some(end) = self.keyword(&mut l, kw, until)? {
                        return self.close(l, end);
                    }
                    continue;
                }
                if self.pos < self.chars.len() {
                    // 별명이 펼쳐졌다.
                    continue;
                }
                if !self.heredocs.is_empty() {
                    return Err(INCOMPLETE.into());
                }
                return match until.first() {
                    None => Ok((l.finish("newline")?, String::new())),
                    Some(&")") if self.depth > 0 => Err(unterminated(')')),
                    Some(_) => Err(INCOMPLETE.into()),
                };
            };
            if delimits(c) {
                let fd = if matches!(c, '<' | '>') {
                    l.take_fd()
                } else {
                    None
                };
                // `이름()` 함수 정의.
                if c == '('
                    && !l.word.is_empty()
                    && l.stage.is_empty()
                    && let Some(name) = l.word.iter().map(bare).collect::<Option<String>>()
                    && self.parens_follow()
                {
                    l.word.clear();
                    self.function(&mut l, name)?;
                    continue;
                }
                let before = self.spliced;
                if let Some(kw) = self.end_word(&mut l)? {
                    if let Some(end) = self.keyword(&mut l, kw, until)? {
                        return self.close(l, end);
                    }
                    continue;
                }
                if self.spliced != before {
                    continue;
                }
                self.pos += 1;
                if let Some(end) = self.operator(&mut l, c, fd, until)? {
                    return self.close(l, end);
                }
                continue;
            }
            self.pos += 1;
            if c == '#' && l.word.is_empty() {
                while self.peek().is_some_and(|c| c != '\n') {
                    self.pos += 1;
                }
                continue;
            }
            // 줄 끝의 `\`는 다음 줄과 잇는다.
            if c == '\\' && self.peek().is_none() && self.depth == 0 {
                return Err(INCOMPLETE.into());
            }
            if c == '\\' && self.peek() == Some('\n') {
                self.pos += 1;
                continue;
            }
            self.word_char(c, &mut l.word)?;
        }
    }

    fn close(&self, l: List, end: String) -> Result<(Script, String), String> {
        let script = l.finish(&end)?;
        if script.is_empty() && !matches!(end.as_str(), ";;" | "esac") {
            return Err(syntax(&end));
        }
        Ok((script, end))
    }

    fn parens_follow(&self) -> bool {
        let mut rest = self.chars[self.pos + 1..]
            .iter()
            .skip_while(|c| matches!(c, ' ' | '\t'));
        rest.next() == Some(&')')
    }

    /// 낱말 사이의 기호 하나. 목록을 닫는 기호였으면 그것을 돌려준다.
    fn operator(
        &mut self,
        l: &mut List,
        c: char,
        fd: Option<u8>,
        until: &[&str],
    ) -> Result<Option<String>, String> {
        match c {
            '\n' => {
                let docs = std::mem::take(&mut self.heredocs);
                for (end, strip, quoted, slot) in docs {
                    let _ = slot.set(self.heredoc_body(&end, strip, quoted)?);
                }
                if l.pending.is_some() {
                    return Err(syntax("newline"));
                }
                if !l.stage.is_empty() {
                    l.end_pipeline("newline", Link::Then)?;
                }
            }
            '|' => {
                if self.eat('|') {
                    l.end_pipeline("||", Link::Or)?;
                } else {
                    if self.eat('&') {
                        l.stage.redirects.push(Redirect::Dup { from: 2, to: 1 });
                    }
                    l.end_stage("|")?;
                }
            }
            ';' => {
                if self.peek() == Some(';') && until.contains(&";;") {
                    self.pos += 1;
                    return Ok(Some(";;".into()));
                }
                l.end_pipeline(";", Link::Then)?;
            }
            '&' => {
                if self.eat('&') {
                    l.end_pipeline("&&", Link::And)?;
                } else if self.eat('>') {
                    let append = self.eat('>');
                    self.redirect(l, true, true, append)?;
                } else if self.pos >= 2
                    && !delimits(self.chars[self.pos - 2])
                    && self.peek().is_some_and(|c| c != ' ')
                {
                    // `a=1&b=2`를 따옴표 없이 친 경우.
                    return Err("&는 셸에서 다른 뜻이에요. &가 든 주소나 값은 통째로 따옴표로 감싸세요. 예: curl -d 'a=1&b=2' 주소".into());
                } else {
                    return Err(unsupported(
                        "&",
                        "뒤에서 돌리는 실행은 없어요. 명령을 그냥 치거나 ; 로 이어 주세요.",
                    ));
                }
            }
            '>' => {
                let append = self.eat('>');
                if !append && self.eat('&') {
                    match self.peek() {
                        Some(to @ ('1' | '2')) => {
                            self.pos += 1;
                            let to = if to == '1' { 1 } else { 2 };
                            l.stage.redirects.push(Redirect::Dup {
                                from: fd.unwrap_or(1),
                                to,
                            });
                        }
                        Some('-') => {
                            return Err(unsupported(">&-", "버리려면 > /dev/null 을 쓰세요."));
                        }
                        // `>& 파일`은 `&> 파일`과 같다.
                        _ => self.redirect(l, true, true, false)?,
                    }
                    return Ok(None);
                }
                self.eat('|');
                let fd = fd.unwrap_or(1);
                if !(1..=2).contains(&fd) {
                    return Err(unsupported(
                        &format!("{fd}>"),
                        "파일 번호는 1(출력)과 2(오류)만 돼요.",
                    ));
                }
                self.redirect(l, fd == 1, fd == 2, append)?;
            }
            '<' => {
                if fd.is_some_and(|fd| fd != 0) || self.peek() == Some('(') {
                    return Err(unsupported("<", "< 파일 이름 으로만 쓸 수 있어요."));
                }
                if l.pending.is_some() {
                    return Err(syntax("<"));
                }
                if !self.eat('<') {
                    l.pending = Some(Pending::Input);
                } else if self.eat('<') {
                    l.pending = Some(Pending::Text);
                } else {
                    self.heredoc(l)?;
                }
            }
            '(' => {
                if !l.stage.is_empty() || l.pending.is_some() {
                    return Err(syntax("("));
                }
                let compound = if self.peek() == Some('(') {
                    self.pos += 1;
                    Compound::Arith(self.arith_text()?)
                } else {
                    Compound::Subshell(self.nested(&[")"])?.0)
                };
                l.stage.compound = Some(Arc::new(compound));
            }
            ')' => {
                if until.contains(&")") {
                    return Ok(Some(")".into()));
                }
                return Err(syntax(")"));
            }
            _ => {}
        }
        Ok(None)
    }

    fn heredoc(&mut self, l: &mut List) -> Result<(), String> {
        let strip = self.eat('-');
        while self.eat(' ') || self.eat('\t') {}
        let (mut end, mut quoted) = (String::new(), false);
        while let Some(c) = self.peek().filter(|c| !delimits(*c)) {
            self.pos += 1;
            if matches!(c, '\'' | '"' | '\\') {
                quoted = true;
            } else {
                end.push(c);
            }
        }
        if end.is_empty() {
            return Err(syntax("newline"));
        }
        let slot = Arc::new(OnceLock::new());
        l.stage.redirects.push(Redirect::Here(slot.clone()));
        self.heredocs.push((end, strip, quoted, slot));
        Ok(())
    }

    fn heredoc_body(&mut self, end: &str, strip: bool, quoted: bool) -> Result<Word, String> {
        let mut body = String::new();
        loop {
            if self.pos >= self.chars.len() {
                return Err(INCOMPLETE.into());
            }
            let from = self.pos;
            while self.peek().is_some_and(|c| c != '\n') {
                self.pos += 1;
            }
            let mut line: String = self.chars[from..self.pos].iter().collect();
            // 끝말 줄 뒤의 줄바꿈은 다음 명령의 구분자로 남긴다.
            if strip {
                line = line.trim_start_matches('\t').to_string();
            }
            if line == end {
                break;
            }
            body.push_str(&line);
            body.push('\n');
            self.pos += 1;
        }
        if quoted {
            return Ok(vec![Part::Text {
                text: body,
                quoted: true,
            }]);
        }
        let mut sub = self.sub(body.chars().collect());
        let mut atoms = vec![Atom::Quote];
        while let Some(c) = sub.next() {
            match c {
                '\\' if matches!(sub.peek(), Some('\\' | '$' | '`')) => {
                    atoms.extend(sub.next().map(|c| Atom::Char(c, true)));
                }
                '$' => sub.dollar(&mut atoms, true)?,
                '`' => {
                    let list = sub.backtick()?;
                    atoms.push(Atom::Part(Part::Sub { list, quoted: true }));
                }
                ch => atoms.push(Atom::Char(ch, true)),
            }
        }
        Ok(to_word(&atoms))
    }

    fn sub(&self, chars: Vec<char>) -> Self {
        Lexer {
            chars,
            pos: 0,
            depth: self.depth + 1,
            nest: self.nest,
            aliases: self.aliases,
            expanding: Vec::new(),
            spliced: 0,
            heredocs: Vec::new(),
        }
    }

    fn nested(&mut self, until: &[&str]) -> Result<(Script, String), String> {
        self.nest += 1;
        if self.nest > MAX_NEST {
            return Err(unsupported("if·for·( )", "복합 명령을 너무 깊게 겹쳤어요."));
        }
        let found = self.list(until);
        self.nest -= 1;
        found
    }

    /// 명령 자리에서 만난 예약어. 목록을 닫는 말이면 돌려준다.
    fn keyword(
        &mut self,
        l: &mut List,
        kw: String,
        until: &[&str],
    ) -> Result<Option<String>, String> {
        if until.contains(&kw.as_str()) {
            return Ok(Some(kw));
        }
        let compound = match kw.as_str() {
            "!" if !l.negate => {
                l.negate = true;
                return Ok(None);
            }
            "if" => {
                let mut arms = Vec::new();
                let otherwise = loop {
                    let cond = self.nested(&["then"])?.0;
                    let (body, end) = self.nested(&["elif", "else", "fi"])?;
                    arms.push((cond, body));
                    match end.as_str() {
                        "elif" => {}
                        "else" => break self.nested(&["fi"])?.0,
                        _ => break Vec::new(),
                    }
                };
                Compound::If { arms, otherwise }
            }
            "while" | "until" => Compound::While {
                until: kw == "until",
                cond: self.nested(&["do"])?.0,
                body: self.nested(&["done"])?.0,
            },
            "for" => self.for_loop()?,
            "case" => self.case()?,
            "{" => Compound::Group(self.nested(&["}"])?.0),
            "function" => {
                self.blanks(false);
                let name = self.name();
                if name.is_empty() {
                    return Err(syntax("function"));
                }
                self.blanks(false);
                if self.peek() == Some('(') && self.parens_follow() {
                    self.skip_parens();
                }
                self.function_body(l, name)?;
                return Ok(None);
            }
            "[[" => {
                return Err(unsupported(
                    "[[",
                    "조건은 [ -f 파일 ], [ \"$x\" = 값 ] 처럼 [ ] 로 적어 주세요.",
                ));
            }
            "select" => {
                return Err(unsupported(
                    "select",
                    "고르는 메뉴는 없어요. case를 써 보세요.",
                ));
            }
            _ => return Err(syntax(&kw)),
        };
        l.stage.compound = Some(Arc::new(compound));
        Ok(None)
    }

    fn skip_parens(&mut self) {
        while self.next().is_some_and(|c| c != ')') {}
    }

    /// `이름` 뒤의 `()`부터.
    fn function(&mut self, l: &mut List, name: String) -> Result<(), String> {
        self.skip_parens();
        self.function_body(l, name)
    }

    fn function_body(&mut self, l: &mut List, name: String) -> Result<(), String> {
        self.blanks(true);
        let body = match self.peek() {
            None => return Err(INCOMPLETE.into()),
            Some('(') => {
                self.pos += 1;
                Compound::Subshell(self.nested(&[")"])?.0)
            }
            Some('{') if self.at_word("{") => {
                self.pos += 1;
                Compound::Group(self.nested(&["}"])?.0)
            }
            Some(_) => return Err(syntax(&name)),
        };
        l.stage.compound = Some(Arc::new(Compound::Func {
            name,
            body: Arc::new(body),
        }));
        Ok(())
    }

    /// `((` 뒤부터 짝이 맞는 `))`까지의 글.
    fn arith_text(&mut self) -> Result<String, String> {
        let (from, mut depth) = (self.pos, 0usize);
        while let Some(c) = self.next() {
            match c {
                '(' => depth += 1,
                ')' if depth > 0 => depth -= 1,
                ')' if self.eat(')') => {
                    return Ok(self.chars[from..self.pos - 2].iter().collect());
                }
                ')' => return Err(syntax(")")),
                _ => {}
            }
        }
        Err(unterminated(')'))
    }

    /// 다음 구분자까지의 낱말 하나. 없으면 `None`.
    fn one_word(&mut self) -> Result<Option<Vec<Atom>>, String> {
        let mut word = Vec::new();
        while let Some(c) = self.peek().filter(|c| !delimits(*c)) {
            self.pos += 1;
            self.word_char(c, &mut word)?;
        }
        Ok((!word.is_empty()).then_some(word))
    }

    fn for_loop(&mut self) -> Result<Compound, String> {
        self.blanks(false);
        if self.peek() == Some('(') && self.chars.get(self.pos + 1) == Some(&'(') {
            self.pos += 2;
            let head = self.arith_text()?;
            let parts: Vec<&str> = head.split(';').collect();
            let [init, cond, step] = parts[..] else {
                return Err(syntax("(("));
            };
            self.blanks(false);
            self.eat(';');
            let body = self.do_block()?;
            return Ok(Compound::ForArith {
                init: init.into(),
                cond: cond.into(),
                step: step.into(),
                body,
            });
        }
        let var = self.name();
        if !is_name(&var) {
            return Err(syntax("for"));
        }
        self.blanks(true);
        let mut words = None;
        if self.at_word("in") {
            self.pos += 2;
            let mut found = Vec::new();
            loop {
                self.blanks(false);
                match self.peek() {
                    None => return Err(INCOMPLETE.into()),
                    Some(';' | '\n') => break,
                    Some(c) => match self.one_word()? {
                        Some(atoms) => {
                            found.extend(braces(&atoms)?.iter().map(|w| to_word(w)));
                        }
                        None => return Err(syntax(&c.to_string())),
                    },
                }
            }
            words = Some(found);
        }
        self.eat(';');
        Ok(Compound::For {
            var,
            words,
            body: self.do_block()?,
        })
    }

    fn do_block(&mut self) -> Result<Script, String> {
        self.blanks(true);
        if self.peek().is_none() {
            return Err(INCOMPLETE.into());
        }
        if !self.at_word("do") {
            return Err(syntax("do"));
        }
        self.pos += 2;
        Ok(self.nested(&["done"])?.0)
    }

    fn case(&mut self) -> Result<Compound, String> {
        self.blanks(false);
        let Some(atoms) = self.one_word()? else {
            return Err(syntax("case"));
        };
        self.blanks(true);
        if self.peek().is_none() {
            return Err(INCOMPLETE.into());
        }
        if !self.at_word("in") {
            return Err(syntax("case"));
        }
        self.pos += 2;
        let mut arms = Vec::new();
        loop {
            self.blanks(true);
            if self.peek().is_none() {
                return Err(INCOMPLETE.into());
            }
            if self.at_word("esac") {
                self.pos += 4;
                break;
            }
            self.eat('(');
            let mut patterns = Vec::new();
            loop {
                self.blanks(false);
                let Some(p) = self.one_word()? else {
                    return Err(syntax(")"));
                };
                patterns.push(to_word(&p));
                self.blanks(false);
                match self.next() {
                    Some('|') => {}
                    Some(')') => break,
                    None => return Err(INCOMPLETE.into()),
                    Some(c) => return Err(syntax(&c.to_string())),
                }
            }
            let (body, end) = self.nested(&[";;", "esac"])?;
            arms.push((patterns, body));
            if end == "esac" {
                break;
            }
        }
        Ok(Compound::Case {
            word: to_word(&atoms),
            arms,
        })
    }

    fn redirect(&mut self, l: &mut List, out: bool, err: bool, append: bool) -> Result<(), String> {
        if l.pending.is_some() {
            return Err(syntax(">"));
        }
        l.pending = Some(Pending::File { out, err, append });
        Ok(())
    }

    fn double(&mut self, word: &mut Vec<Atom>) -> Result<(), String> {
        word.push(Atom::Quote);
        loop {
            match self.next() {
                Some('"') => return Ok(()),
                Some('\\') if matches!(self.peek(), Some('"' | '\\' | '$' | '`')) => {
                    word.extend(self.next().map(|c| Atom::Char(c, true)));
                }
                Some('$') => self.dollar(word, true)?,
                Some('`') => {
                    let list = self.backtick()?;
                    word.push(Atom::Part(Part::Sub { list, quoted: true }));
                }
                Some(ch) => word.push(Atom::Char(ch, true)),
                None => return Err(unterminated('"')),
            }
        }
    }

    fn name(&mut self) -> String {
        let start = self.pos;
        while self
            .peek()
            .is_some_and(|c| c.is_ascii_alphanumeric() || c == '_')
        {
            self.pos += 1;
        }
        self.chars[start..self.pos].iter().collect()
    }

    /// `${이름…}`에서 연산자 뒤부터 짝 `}`까지의 낱말.
    fn braced_word(&mut self) -> Result<Word, String> {
        if self.depth >= MAX_DEPTH {
            return Err(unsupported("${ }", "${ }를 너무 깊게 겹쳤어요."));
        }
        self.depth += 1;
        let mut word = Vec::new();
        loop {
            match self.next() {
                Some('}') => break,
                Some(c) => self.word_char(c, &mut word)?,
                None => return Err(unterminated('}')),
            }
        }
        self.depth -= 1;
        Ok(to_word(&word))
    }

    fn dollar(&mut self, word: &mut Vec<Atom>, quoted: bool) -> Result<(), String> {
        let var = |name: String, op| Atom::Part(Part::Var { name, quoted, op });
        match self.peek() {
            Some('(') => {
                self.pos += 1;
                if self.eat('(') {
                    let expr = self.arith_text()?;
                    word.push(Atom::Part(Part::Arith { expr, quoted }));
                    return Ok(());
                }
                if self.depth >= MAX_DEPTH {
                    return Err(unsupported("$( )", "명령 치환을 너무 깊게 겹쳤어요."));
                }
                self.depth += 1;
                let list = self.list(&[")"]).map(|(list, _)| list);
                self.depth -= 1;
                // `$()`는 아무것도 아니다.
                word.push(Atom::Part(Part::Sub {
                    list: list?,
                    quoted,
                }));
            }
            Some('{') => {
                self.pos += 1;
                let length = self.peek() == Some('#') && self.chars.get(self.pos + 1) != Some(&'}');
                self.pos += usize::from(length);
                let mut name = self.name();
                if name.is_empty() && self.peek().is_some_and(|c| "?#$@*".contains(c)) {
                    name.extend(self.next());
                }
                let bad = || {
                    unsupported(
                        "${ }",
                        "${이름}, ${#이름}, ${이름:-기본값}, ${이름%.txt}, ${이름#*/} 처럼 적어 주세요.",
                    )
                };
                if name.is_empty() {
                    return Err(bad());
                }
                let op = match self.next() {
                    Some('}') if length => VarOp::Length,
                    Some('}') => VarOp::Get,
                    _ if length => return Err(bad()),
                    Some(':') => match self.next() {
                        Some(kind @ ('-' | '=' | '+')) => VarOp::Or {
                            kind,
                            colon: true,
                            word: self.braced_word()?,
                        },
                        _ => return Err(bad()),
                    },
                    Some(kind @ ('-' | '=' | '+')) => VarOp::Or {
                        kind,
                        colon: false,
                        word: self.braced_word()?,
                    },
                    Some(c @ ('#' | '%')) => VarOp::Trim {
                        suffix: c == '%',
                        longest: self.eat(c),
                        word: self.braced_word()?,
                    },
                    _ => return Err(bad()),
                };
                word.push(var(name, op));
            }
            Some('\'') if !quoted => {
                self.pos += 1;
                let mut raw = String::new();
                loop {
                    match self.next() {
                        Some('\'') => break,
                        Some('\\') => {
                            raw.push('\\');
                            match self.next() {
                                Some('\'') => {
                                    raw.pop();
                                    raw.push('\'');
                                }
                                other => raw.extend(other),
                            }
                        }
                        Some(ch) => raw.push(ch),
                        None => return Err(unterminated('\'')),
                    }
                }
                word.push(Atom::Quote);
                word.extend(unescape(&raw).0.chars().map(|c| Atom::Char(c, true)));
            }
            Some('"') if !quoted => {}
            Some(c) if c.is_ascii_alphabetic() || c == '_' => {
                let name = self.name();
                word.push(var(name, VarOp::Get));
            }
            Some(c) if c.is_ascii_digit() || "?#$!@*-".contains(c) => {
                self.pos += 1;
                word.push(var(c.to_string(), VarOp::Get));
            }
            _ => word.push(Atom::Char('$', quoted)),
        }
        Ok(())
    }

    fn backtick(&mut self) -> Result<Script, String> {
        let mut raw = Vec::new();
        loop {
            match self.next() {
                Some('`') => break,
                Some('\\') if matches!(self.peek(), Some('`' | '\\' | '$')) => {
                    raw.extend(self.next());
                }
                Some(c) => raw.push(c),
                None => return Err(unterminated('`')),
            }
        }
        if self.depth >= MAX_DEPTH {
            return Err(unsupported("` `", "명령 치환을 너무 깊게 겹쳤어요."));
        }
        match self.sub(raw).list(&[]) {
            Err(e) if e == INCOMPLETE => Err(unterminated('`')),
            found => Ok(found?.0),
        }
    }
}

/// `이름=값`, `이름+=값`. 따옴표 없는 이름과 `=`로 시작해야 한다.
fn assignment(atoms: &[Atom]) -> Option<Assign> {
    let eq = atoms
        .iter()
        .position(|a| matches!(a, Atom::Char('=', false)))?;
    let append = eq > 0 && matches!(atoms[eq - 1], Atom::Char('+', false));
    let name = atoms[..eq - usize::from(append)]
        .iter()
        .map(|a| match a {
            Atom::Char(c, false) => Some(*c),
            _ => None,
        })
        .collect::<Option<String>>()?;
    is_name(&name).then(|| Assign {
        name,
        append,
        value: to_word(&atoms[eq + 1..]),
    })
}

pub fn is_name(s: &str) -> bool {
    s.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_')
        && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}

fn to_word(atoms: &[Atom]) -> Word {
    let mut word = Word::new();
    let mut i = 0;
    if matches!(atoms.first(), Some(Atom::Char('~', false))) {
        let name: String = atoms[1..]
            .iter()
            .map_while(|a| match a {
                Atom::Char(c, false) if c.is_ascii_alphanumeric() || "_-".contains(*c) => Some(*c),
                _ => None,
            })
            .collect();
        let end = 1 + name.len();
        if matches!(atoms.get(end), None | Some(Atom::Char('/', false))) {
            word.push(Part::Home(name));
            i = end;
        }
    }
    for atom in &atoms[i..] {
        let (ch, q) = match atom {
            Atom::Part(p) => {
                word.push(p.clone());
                continue;
            }
            Atom::Quote => (None, true),
            Atom::Char(c, q) => (Some(*c), *q),
        };
        match word.last_mut() {
            Some(Part::Text { text, quoted }) if *quoted == q => text.extend(ch),
            _ => word.push(Part::Text {
                text: ch.into_iter().collect(),
                quoted: q,
            }),
        }
    }
    word
}

fn too_many() -> String {
    format!(
        "bash: 중괄호 {{ }}가 만드는 낱말이 너무 많아요(최대 {MAX_BRACE}개).\n  → 범위를 줄여 주세요. 예: {{1..100}}"
    )
}

fn bare(a: &Atom) -> Option<char> {
    match a {
        Atom::Char(c, false) => Some(*c),
        _ => None,
    }
}

/// bash의 중괄호 펼치기. 쉼표나 `..` 범위가 없는 `{}`는 글자 그대로다.
fn braces(atoms: &[Atom]) -> Result<Vec<Vec<Atom>>, String> {
    for open in 0..atoms.len() {
        if bare(&atoms[open]) != Some('{') {
            continue;
        }
        let (mut depth, mut commas, mut close) = (0, Vec::new(), None);
        for (i, a) in atoms.iter().enumerate().skip(open) {
            match bare(a) {
                Some('{') => depth += 1,
                Some('}') => {
                    depth -= 1;
                    if depth == 0 {
                        close = Some(i);
                        break;
                    }
                }
                Some(',') if depth == 1 => commas.push(i),
                _ => {}
            }
        }
        let Some(close) = close else { continue };
        let middle = if commas.is_empty() {
            match range(&atoms[open + 1..close])? {
                Some(items) => items,
                None => continue,
            }
        } else {
            let mut items = Vec::new();
            let mut from = open + 1;
            for to in commas.into_iter().chain([close]) {
                items.extend(braces(&atoms[from..to])?);
                if items.len() > MAX_BRACE {
                    return Err(too_many());
                }
                from = to + 1;
            }
            items
        };
        let tails = braces(&atoms[close + 1..])?;
        if middle.len() * tails.len() > MAX_BRACE {
            return Err(too_many());
        }
        let head = &atoms[..open];
        return Ok(middle
            .iter()
            .flat_map(|m| tails.iter().map(move |t| [head, m, t].concat()))
            .collect());
    }
    Ok(vec![atoms.to_vec()])
}

/// `1..5`, `a..e`, `01..10..3`.
fn range(inner: &[Atom]) -> Result<Option<Vec<Vec<Atom>>>, String> {
    let Some(text) = inner.iter().map(bare).collect::<Option<String>>() else {
        return Ok(None);
    };
    let parts: Vec<&str> = text.split("..").collect();
    let (from, to, step) = match parts[..] {
        [a, b] => (a, b, 1),
        [a, b, s] => match s.parse::<i64>() {
            Ok(s) => (a, b, s.unsigned_abs().max(1)),
            Err(_) => return Ok(None),
        },
        _ => return Ok(None),
    };
    let letter = |s: &str| {
        let mut c = s.chars();
        match (c.next(), c.next()) {
            (Some(c), None) if c.is_ascii_alphabetic() => Some(c as i64),
            _ => None,
        }
    };
    let (a, b, letters) = match (from.parse::<i64>(), to.parse::<i64>()) {
        (Ok(a), Ok(b)) => (a, b, false),
        _ => match (letter(from), letter(to)) {
            (Some(a), Some(b)) => (a, b, true),
            _ => return Ok(None),
        },
    };
    let count = a.abs_diff(b) / step + 1;
    if count > MAX_BRACE as u64 {
        return Err(too_many());
    }
    // `{01..10}`은 자릿수를 0으로 맞춘다.
    let padded = |s: &str| {
        let d = s.trim_start_matches('-');
        d.len() > 1 && d.starts_with('0')
    };
    let width = if padded(from) || padded(to) {
        from.len().max(to.len())
    } else {
        0
    };
    Ok(Some(
        (0..count)
            .map(|i| {
                let by = (i * step) as i64;
                let n = if a <= b { a + by } else { a - by };
                let item = if letters {
                    char::from(n as u8).to_string()
                } else {
                    format!("{n:0width$}")
                };
                item.chars().map(|c| Atom::Char(c, false)).collect()
            })
            .collect(),
    ))
}

/// 빈 줄이면 빈 목록. 끝나지 않은 입력은 [`INCOMPLETE`].
pub fn parse(line: &str, aliases: &BTreeMap<String, String>) -> Result<Script, String> {
    let lexer = Lexer {
        chars: line.chars().collect(),
        pos: 0,
        depth: 0,
        nest: 0,
        aliases,
        expanding: Vec::new(),
        spliced: 0,
        heredocs: Vec::new(),
    };
    Ok({ lexer }.list(&[])?.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(line: &str) -> Result<Script, String> {
        super::parse(line, &BTreeMap::new())
    }

    /// 변수·치환이 없는 줄의 낱말.
    fn words(line: &str) -> Vec<Vec<String>> {
        parse(line)
            .unwrap()
            .into_iter()
            .flat_map(|p| p.stages)
            .map(|s| s.words.iter().map(text).collect())
            .collect()
    }

    fn text(word: &Word) -> String {
        word.iter()
            .map(|p| match p {
                Part::Text { text, .. } => text.clone(),
                Part::Home(name) => format!("~{name}"),
                other => format!("{other:?}"),
            })
            .collect()
    }

    #[test]
    fn splits_words_quotes_and_comments() {
        assert_eq!(words("  ls   -l  a "), [["ls", "-l", "a"]]);
        assert_eq!(
            words(r#"echo "a  b" 'c d' e\ f"#),
            [["echo", "a  b", "c d", "e f"]]
        );
        assert_eq!(
            words(r#"echo "say \"hi\"" ''"#),
            [["echo", "say \"hi\"", ""]]
        );
        assert_eq!(words("echo a'b'\"c\""), [["echo", "abc"]]);
        assert_eq!(words("echo a#b # c ' \" $("), [["echo", "a#b"]]);
        assert_eq!(
            words(r"echo $'a\tb' a$ '$x'"),
            [["echo", "a\tb", "a$", "$x"]]
        );
        assert!(parse("   ").unwrap().is_empty());
        assert!(parse("# 주석").unwrap().is_empty());
    }

    #[test]
    fn braces_follow_bash() {
        for (line, want) in [
            ("{a,b}{1..3}", "a1 a2 a3 b1 b2 b3"),
            ("x{,y}", "x xy"),
            ("{3..1}", "3 2 1"),
            ("{08..10}", "08 09 10"),
            ("{a..e..2}", "a c e"),
            ("a{b{c,d},e}", "abc abd ae"),
            ("{a}{b,c}", "{a}b {a}c"),
            ("{a} {} {a,b \\{a,b} \"{a,b}\"", "{a} {} {a,b {a,b} {a,b}"),
        ] {
            assert_eq!(
                words(&format!("e {line}"))[0][1..].join(" "),
                want,
                "{line}"
            );
        }
        for line in ["e {1..999999999}", "e {1..100}{1..100}"] {
            assert!(parse(line).unwrap_err().contains("너무 많아요"), "{line}");
        }
        assert!(parse(&format!("e {}", "{a,b}".repeat(30))).is_err());
    }

    #[test]
    fn redirects_in_order() {
        let stage = |line: &str| parse(line).unwrap().remove(0).stages.remove(0);
        let s = stage("cmd >>out 2>&1 < in");
        assert_eq!(s.words.len(), 1);
        assert!(matches!(
            s.redirects[0],
            Redirect::File {
                out: true,
                err: false,
                append: true,
                ..
            }
        ));
        assert_eq!(s.redirects[1], Redirect::Dup { from: 2, to: 1 });
        assert!(matches!(s.redirects[2], Redirect::Input(_)));
        assert!(matches!(
            stage("cmd 2>/dev/null").redirects[0],
            Redirect::File {
                out: false,
                err: true,
                ..
            }
        ));
        assert!(matches!(
            stage("cmd &>f").redirects[0],
            Redirect::File {
                out: true,
                err: true,
                ..
            }
        ));
        // 따옴표 친 2나 붙은 2는 파일 번호가 아니다.
        assert_eq!(stage("echo a2>f").words.len(), 2);
        assert_eq!(stage("echo '2'>f").words.len(), 2);
    }

    #[test]
    fn links_pipelines() {
        let links = |line| {
            parse(line)
                .unwrap()
                .iter()
                .map(|p| p.link)
                .collect::<Vec<_>>()
        };
        assert_eq!(
            links("a && b || c ; d|e"),
            [Link::Then, Link::And, Link::Or, Link::Then]
        );
        assert_eq!(links("a;"), [Link::Then]);
    }

    #[test]
    fn bad_syntax_gets_a_korean_message() {
        for bad in [
            "echo 'x",
            "echo \"x",
            "echo $(ls",
            "echo `x",
            "| ls",
            "ls |",
            "ls | | wc",
            "echo >",
            "; ls",
            "ls ;;",
            "a &&",
            "a ||",
            "&& a",
            "a && ; b",
            "echo > {a,b}",
            "a &",
            "curl a?x=1&y=2",
            "echo )",
            "fi",
            "for i in 1 2; echo; done",
            "if true; then fi",
            "echo ${x:?}",
        ] {
            let e = parse(bad).unwrap_err();
            assert!(e.contains(['요', '다']), "{bad}: {e}");
        }
        assert_eq!(words("echo '$ * ; |'"), [["echo", "$ * ; |"]]);
    }

    #[test]
    fn unfinished_input_waits_for_more_lines() {
        for line in [
            "if true; then",
            "for i in 1 2; do echo $i",
            "while true",
            "case $x in",
            "f() {",
            "(ls",
            "cat <<EOF",
            "cat <<EOF\nbody",
        ] {
            assert_eq!(parse(line).unwrap_err(), INCOMPLETE, "{line}");
        }
        for line in [
            "if true; then\nls\nfi",
            "for i in 1 2\ndo\necho $i\ndone",
            "cat <<EOF\nbody\nEOF",
            "f() { echo; }; (ls) | wc -l; echo $((1+1)) ${x:-y}",
        ] {
            assert!(parse(line).is_ok(), "{line}");
        }
    }
}
