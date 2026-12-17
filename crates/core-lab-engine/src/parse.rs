//! 셸 한 줄 파서: 따옴표, 이스케이프, 주석, 중괄호 `{a,b}` `{1..5}`, 변수, 명령 치환, 파이프,
//! 리다이렉트, `&&` `||` `;`. 변수와 명령 치환은 실행할 때 펼쳐야 해서 낱말을 조각으로 돌려준다.
//! 그 밖의 문법은 친절한 안내로 거절한다.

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
        /// `${#name}`: 값의 글자 수.
        length: bool,
    },
    /// `$( )`, 백틱.
    Sub {
        list: Vec<Pipeline>,
        quoted: bool,
    },
    /// 낱말 맨 앞의 `~`, `~이름`.
    Home(String),
}

pub type Word = Vec<Part>;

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
    pub stages: Vec<Stage>,
}

/// 중괄호 하나가 만들 수 있는 낱말 수의 상한.
const MAX_BRACE: usize = 1000;
/// `$( )` 안의 `$( )` 깊이 상한.
const MAX_DEPTH: usize = 8;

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

const RESERVED: &[&str] = &[
    "if", "then", "elif", "else", "fi", "for", "while", "until", "do", "done", "case", "esac",
    "function", "select", "{", "}", "[[",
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
    chars: &'a [char],
    pos: usize,
    depth: usize,
}

/// 한 목록(줄 전체 또는 `$( )` 안)을 읽는 동안의 상태.
#[derive(Default)]
struct List {
    pipelines: Vec<Pipeline>,
    stages: Vec<Stage>,
    stage: Stage,
    link: Link,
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
    fn end_word(&mut self) -> Result<(), String> {
        if self.word.is_empty() {
            return Ok(());
        }
        let atoms = std::mem::take(&mut self.word);
        if let Some(pending) = self.pending.take() {
            let mut words = braces(&atoms)?;
            if words.len() != 1 {
                return Err(
                    "bash: ambiguous redirect\n  → > 뒤에는 파일 이름 하나만 적어 주세요.".into(),
                );
            }
            let target = to_word(&words.remove(0));
            self.stage.redirects.push(match pending {
                Pending::File { out, err, append } => Redirect::File {
                    out,
                    err,
                    append,
                    target,
                },
                Pending::Input => Redirect::Input(target),
                Pending::Text => Redirect::Text(target),
            });
            return Ok(());
        }
        if self.stage.words.is_empty() {
            if let Some(a) = assignment(&atoms) {
                self.stage.assigns.push(a);
                return Ok(());
            }
            let bare: String = atoms
                .iter()
                .map(|a| match a {
                    Atom::Char(c, false) => *c,
                    _ => '\0',
                })
                .collect();
            if RESERVED.contains(&bare.as_str()) {
                return Err(unsupported(
                    &bare,
                    "if·for·while 같은 문법은 없어요. 같은 일을 여러 번 하려면 {1..5}나 *를 쓰고, 조건은 && 와 || 로 적어 보세요.",
                ));
            }
            if bare == "!" {
                return Err(unsupported("!", "성공·실패는 && 와 || 로 나눠 보세요."));
            }
        }
        for w in braces(&atoms)? {
            // `export a=~/x`처럼 인자가 대입 꼴이면 `=` 뒤의 `~`도 바꾼다.
            self.stage.words.push(to_word(&w));
        }
        Ok(())
    }

    fn end_stage(&mut self, token: &str) -> Result<(), String> {
        if self.pending.is_some() {
            return Err(syntax(token));
        }
        let s = &self.stage;
        if s.words.is_empty() && s.assigns.is_empty() && s.redirects.is_empty() {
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
            stages,
        });
        self.link = next;
        Ok(())
    }

    fn finish(mut self) -> Result<Vec<Pipeline>, String> {
        self.end_word()?;
        let s = &self.stage;
        let empty = s.words.is_empty() && s.assigns.is_empty() && s.redirects.is_empty();
        // 빈 줄이거나 `;`로 끝난 줄.
        if empty && self.stages.is_empty() && self.pending.is_none() && self.link == Link::Then {
            return Ok(self.pipelines);
        }
        self.end_pipeline("newline", Link::Then)?;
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

    /// `closing`이면 짝 `)`까지, 아니면 끝까지 읽는다.
    fn list(&mut self, closing: bool) -> Result<Vec<Pipeline>, String> {
        let mut l = List::default();
        while let Some(c) = self.next() {
            match c {
                ' ' | '\t' => l.end_word()?,
                '#' if l.word.is_empty() => {
                    if closing {
                        return Err(unterminated(')'));
                    }
                    self.pos = self.chars.len();
                }
                '\'' => {
                    l.word.push(Atom::Quote);
                    loop {
                        match self.next() {
                            Some('\'') => break,
                            Some(ch) => l.word.push(Atom::Char(ch, true)),
                            None => return Err(unterminated('\'')),
                        }
                    }
                }
                '"' => self.double(&mut l.word)?,
                '\\' => {
                    let ch = self.next().unwrap_or('\\');
                    l.word.push(Atom::Char(ch, true));
                }
                '$' => self.dollar(&mut l.word, false)?,
                '`' => {
                    let list = self.backtick()?;
                    l.word.push(Atom::Part(Part::Sub {
                        list,
                        quoted: false,
                    }));
                }
                '|' => {
                    l.end_word()?;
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
                    l.end_word()?;
                    l.end_pipeline(";", Link::Then)?;
                }
                '&' if self.eat('&') => {
                    l.end_word()?;
                    l.end_pipeline("&&", Link::And)?;
                }
                '&' if self.eat('>') => {
                    l.end_word()?;
                    let append = self.eat('>');
                    self.redirect(&mut l, true, true, append)?;
                }
                // `a=1&b=2`를 따옴표 없이 친 경우.
                '&' if !l.word.is_empty() && self.peek().is_some_and(|c| c != ' ') => {
                    return Err("&는 셸에서 다른 뜻이에요. &가 든 주소나 값은 통째로 따옴표로 감싸세요. 예: curl -d 'a=1&b=2' 주소".into());
                }
                '&' => {
                    return Err(unsupported(
                        "&",
                        "뒤에서 돌리는 실행은 없어요. 명령을 그냥 치거나 ; 로 이어 주세요.",
                    ));
                }
                '>' => {
                    let fd = l.take_fd();
                    l.end_word()?;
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
                            _ => self.redirect(&mut l, true, true, false)?,
                        }
                        continue;
                    }
                    self.eat('|');
                    let fd = fd.unwrap_or(1);
                    if !(1..=2).contains(&fd) {
                        return Err(unsupported(
                            &format!("{fd}>"),
                            "파일 번호는 1(출력)과 2(오류)만 돼요.",
                        ));
                    }
                    self.redirect(&mut l, fd == 1, fd == 2, append)?;
                }
                '<' => {
                    let fd = l.take_fd();
                    l.end_word()?;
                    if fd.is_some_and(|fd| fd != 0) || self.peek() == Some('(') {
                        return Err(unsupported("<", "< 파일 이름 으로만 쓸 수 있어요."));
                    }
                    if l.pending.is_some() {
                        return Err(syntax("<"));
                    }
                    l.pending = Some(if self.eat('<') {
                        if !self.eat('<') {
                            return Err(unsupported(
                                "<<",
                                "여러 줄 입력은 없어요. echo -e '첫 줄\\n둘째 줄' | 명령, 또는 명령 <<< '글' 을 써 보세요.",
                            ));
                        }
                        Pending::Text
                    } else {
                        Pending::Input
                    });
                }
                '(' => {
                    return Err(unsupported(
                        "( )",
                        "괄호를 글자로 쓰려면 따옴표로 감싸세요. 명령 결과를 넣으려면 $(명령) 이에요.",
                    ));
                }
                ')' if closing => return l.finish(),
                ')' => return Err(syntax(")")),
                ch => l.word.push(Atom::Char(ch, false)),
            }
        }
        if closing {
            return Err(unterminated(')'));
        }
        l.finish()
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

    fn dollar(&mut self, word: &mut Vec<Atom>, quoted: bool) -> Result<(), String> {
        let var = |name: String, length| {
            Atom::Part(Part::Var {
                name,
                quoted,
                length,
            })
        };
        match self.peek() {
            Some('(') => {
                self.pos += 1;
                if self.peek() == Some('(') {
                    return Err(unsupported(
                        "$(( ))",
                        "계산 기능은 없어요. 줄 수를 세려면 wc -l, grep -c 를 써 보세요.",
                    ));
                }
                if self.depth >= MAX_DEPTH {
                    return Err(unsupported("$( )", "명령 치환을 너무 깊게 겹쳤어요."));
                }
                self.depth += 1;
                let list = self.list(true)?;
                self.depth -= 1;
                word.push(Atom::Part(Part::Sub { list, quoted }));
            }
            Some('{') => {
                self.pos += 1;
                let length = self.peek() == Some('#') && self.chars.get(self.pos + 1) != Some(&'}');
                self.pos += usize::from(length);
                let mut name = self.name();
                if name.is_empty() && matches!(self.peek(), Some('?' | '#' | '$')) {
                    name.extend(self.next());
                }
                if name.is_empty() || !self.eat('}') {
                    return Err(unsupported("${ }", "${이름}, ${#이름} 만 돼요."));
                }
                word.push(var(name, length));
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
                word.push(var(name, false));
            }
            Some(c) if c.is_ascii_digit() || "?#$!@*-".contains(c) => {
                self.pos += 1;
                word.push(var(c.to_string(), false));
            }
            _ => word.push(Atom::Char('$', quoted)),
        }
        Ok(())
    }

    fn backtick(&mut self) -> Result<Vec<Pipeline>, String> {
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
        Lexer {
            chars: &raw,
            pos: 0,
            depth: self.depth + 1,
        }
        .list(false)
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

/// 빈 줄이면 빈 목록.
pub fn parse(line: &str) -> Result<Vec<Pipeline>, String> {
    let chars: Vec<char> = line.chars().collect();
    Lexer {
        chars: &chars,
        pos: 0,
        depth: 0,
    }
    .list(false)
}

#[cfg(test)]
mod tests {
    use super::*;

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
            "(ls)",
            "echo )",
            "for i in 1 2; do echo; done",
            "if true; then ls; fi",
            "echo $((1+1))",
            "echo ${x:-y}",
            "cat << EOF",
        ] {
            let e = parse(bad).unwrap_err();
            assert!(e.contains(['요', '다']), "{bad}: {e}");
        }
        assert_eq!(words("echo '$ * ; |'"), [["echo", "$ * ; |"]]);
    }
}
