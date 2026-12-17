//! `$(( ))`, `(( ))`, `for (( ))`의 정수 계산. 변수는 세션 안의 것만 읽고 쓴다.
use crate::session::Session;

/// 괄호와 `-`가 겹치는 깊이, 식 하나의 글자 수.
const MAX_DEPTH: usize = 64;
const MAX_LEN: usize = 4096;

#[derive(Debug, Clone, PartialEq)]
enum Tok {
    Num(i64),
    Name(String),
    Op(&'static str),
}

/// 긴 것부터 견준다.
const OPS: &[&str] = &[
    "**", "++", "--", "+=", "-=", "*=", "/=", "%=", "==", "!=", "<=", ">=", "&&", "||", "<<", ">>",
    "+", "-", "*", "/", "%", "<", ">", "=", "!", "(", ")", "?", ":", ",", "&", "|", "^", "~",
];

fn lex(expr: &str) -> Result<Vec<Tok>, String> {
    let s: Vec<char> = expr.chars().collect();
    let (mut out, mut i) = (Vec::new(), 0);
    while i < s.len() {
        let c = s[i];
        let word = |from: usize| {
            (from..s.len())
                .find(|&j| !s[j].is_ascii_alphanumeric() && s[j] != '_')
                .unwrap_or(s.len())
        };
        if c.is_whitespace() || "${}".contains(c) {
            i += 1;
        } else if c.is_ascii_digit() && i > 0 && "${".contains(s[i - 1]) {
            // `$1`
            out.push(Tok::Name(c.to_string()));
            i += 1;
        } else if c.is_ascii_digit() {
            let end = word(i);
            let text: String = s[i..end].iter().collect();
            let n = if let Some(hex) = text.strip_prefix("0x") {
                i64::from_str_radix(hex, 16)
            } else if text.len() > 1 && text.starts_with('0') {
                i64::from_str_radix(&text, 8)
            } else {
                text.parse()
            };
            out.push(Tok::Num(n.map_err(|_| {
                format!("{text}: value too great for base (error token is \"{text}\")")
            })?));
            i = end;
        } else if c.is_ascii_alphabetic() || c == '_' || c == '#' {
            let end = word(i + 1);
            out.push(Tok::Name(s[i..end].iter().collect()));
            i = end;
        } else {
            let rest: String = s[i..].iter().take(2).collect();
            let op = OPS
                .iter()
                .find(|op| rest.starts_with(**op))
                .ok_or_else(|| {
                    format!("syntax error: invalid arithmetic operator (error token is \"{c}\")")
                })?;
            out.push(Tok::Op(op));
            i += op.len();
        }
    }
    Ok(out)
}

fn binding(op: &str) -> Option<u8> {
    Some(match op {
        "," => 1,
        "||" => 4,
        "&&" => 5,
        "|" => 6,
        "^" => 7,
        "&" => 8,
        "==" | "!=" => 9,
        "<" | ">" | "<=" | ">=" => 10,
        "<<" | ">>" => 11,
        "+" | "-" => 12,
        "*" | "/" | "%" => 13,
        "**" => 14,
        _ => return None,
    })
}

fn apply(op: &str, a: i64, b: i64) -> Result<i64, String> {
    Ok(match op {
        "+" => a.wrapping_add(b),
        "-" => a.wrapping_sub(b),
        "*" => a.wrapping_mul(b),
        "/" | "%" if b == 0 => return Err("division by 0 (error token is \"0\")".into()),
        "/" => a.wrapping_div(b),
        "%" => a.wrapping_rem(b),
        "**" if b < 0 => return Err("exponent less than 0".into()),
        "**" => a.wrapping_pow(u32::try_from(b).unwrap_or(u32::MAX)),
        "==" => i64::from(a == b),
        "!=" => i64::from(a != b),
        "<" => i64::from(a < b),
        ">" => i64::from(a > b),
        "<=" => i64::from(a <= b),
        ">=" => i64::from(a >= b),
        "<<" => a.wrapping_shl(b as u32),
        ">>" => a.wrapping_shr(b as u32),
        "&" => a & b,
        "|" => a | b,
        "^" => a ^ b,
        "&&" => i64::from(a != 0 && b != 0),
        "||" => i64::from(a != 0 || b != 0),
        _ => b,
    })
}

struct Eval<'a> {
    session: &'a mut Session,
    toks: Vec<Tok>,
    pos: usize,
    depth: usize,
}

impl Eval<'_> {
    fn eat(&mut self, op: &str) -> bool {
        let hit = matches!(self.toks.get(self.pos), Some(Tok::Op(o)) if *o == op);
        self.pos += usize::from(hit);
        hit
    }

    fn read(&self, name: &str) -> i64 {
        self.session.var(name).trim().parse().unwrap_or(0)
    }

    fn write(&mut self, name: &str, value: i64, live: bool) -> Result<(), String> {
        if live {
            self.session
                .assign(name, value.to_string(), false)
                .map_err(|_| "변수가 너무 많아요".to_string())?;
        }
        Ok(())
    }

    fn operand_expected(&self) -> String {
        let token = match self.toks.get(self.pos) {
            Some(Tok::Op(o)) => (*o).to_string(),
            Some(Tok::Num(n)) => n.to_string(),
            Some(Tok::Name(n)) => n.clone(),
            None => match self.toks.last() {
                Some(Tok::Op(o)) => (*o).to_string(),
                _ => String::new(),
            },
        };
        format!("syntax error: operand expected (error token is \"{token}\")")
    }

    /// `live`가 아니면 값만 읽고 대입하지 않는다(`&&`, `||`, `?:`의 가지 않은 쪽).
    fn expr(&mut self, min: u8, live: bool) -> Result<i64, String> {
        let mut left = self.unary(live)?;
        loop {
            if min <= 2 && self.eat("?") {
                let yes = self.expr(2, live && left != 0)?;
                if !self.eat(":") {
                    return Err("`:' expected for conditional expression".into());
                }
                let no = self.expr(2, live && left == 0)?;
                left = if left != 0 { yes } else { no };
                continue;
            }
            let Some(Tok::Op(op)) = self.toks.get(self.pos).cloned() else {
                return Ok(left);
            };
            let Some(power) = binding(op).filter(|p| *p >= min) else {
                return Ok(left);
            };
            self.pos += 1;
            let run = match op {
                "&&" => live && left != 0,
                "||" => live && left == 0,
                _ => live,
            };
            let right = self.expr(power + u8::from(op != "**"), run)?;
            left = if run || matches!(op, "&&" | "||") {
                apply(op, left, right)?
            } else {
                0
            };
        }
    }

    fn unary(&mut self, live: bool) -> Result<i64, String> {
        self.depth += 1;
        if self.depth > MAX_DEPTH {
            return Err("expression recursion level exceeded".into());
        }
        let v = self.atom(live);
        self.depth -= 1;
        v
    }

    fn atom(&mut self, live: bool) -> Result<i64, String> {
        for step in ["++", "--"] {
            if self.eat(step) {
                let Some(Tok::Name(name)) = self.toks.get(self.pos).cloned() else {
                    return Err(self.operand_expected());
                };
                self.pos += 1;
                let v = self.read(&name) + if step == "++" { 1 } else { -1 };
                self.write(&name, v, live)?;
                return Ok(v);
            }
        }
        if self.eat("-") {
            return Ok(self.unary(live)?.wrapping_neg());
        }
        if self.eat("+") {
            return self.unary(live);
        }
        if self.eat("!") {
            return Ok(i64::from(self.unary(live)? == 0));
        }
        if self.eat("~") {
            return Ok(!self.unary(live)?);
        }
        if self.eat("(") {
            let v = self.expr(1, live)?;
            if !self.eat(")") {
                return Err("missing `)'".into());
            }
            return Ok(v);
        }
        match self.toks.get(self.pos).cloned() {
            Some(Tok::Num(n)) => {
                self.pos += 1;
                Ok(n)
            }
            Some(Tok::Name(name)) => {
                self.pos += 1;
                let old = self.read(&name);
                for op in ["=", "+=", "-=", "*=", "/=", "%="] {
                    if self.eat(op) {
                        let right = self.expr(2, live)?;
                        let v = if op == "=" {
                            right
                        } else if live {
                            apply(&op[..1], old, right)?
                        } else {
                            0
                        };
                        self.write(&name, v, live)?;
                        return Ok(v);
                    }
                }
                if self.eat("++") {
                    self.write(&name, old.wrapping_add(1), live)?;
                } else if self.eat("--") {
                    self.write(&name, old.wrapping_sub(1), live)?;
                }
                Ok(old)
            }
            _ => Err(self.operand_expected()),
        }
    }
}

impl Session {
    /// 식의 값. 오류는 bash가 보여 주는 한 줄.
    pub(crate) fn arith(&mut self, expr: &str) -> Result<i64, String> {
        let fail = |e: String| {
            format!(
                "bash: {}: {e}\n  → $(( )) 안에는 정수 계산만 적어요. 예: echo $(( (3 + 4) * 2 ))\n",
                expr.trim()
            )
        };
        if expr.len() > MAX_LEN {
            return Err(fail("expression too long".into()));
        }
        let toks = lex(expr).map_err(fail)?;
        if toks.is_empty() {
            return Ok(0);
        }
        let mut e = Eval {
            session: self,
            toks,
            pos: 0,
            depth: 0,
        };
        let v = e.expr(1, true).map_err(fail)?;
        if e.pos < e.toks.len() {
            return Err(fail(
                e.operand_expected()
                    .replace("operand expected", "syntax error in expression"),
            ));
        }
        Ok(v)
    }
}
