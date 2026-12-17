//! 복합 명령 실행: `if`, `for`, `while`, `until`, `case`, `( )`, `{ }`, `(( ))`, 함수.
//! 반복·시간·깊이에 상한이 있고, 넘으면 그 줄 전체를 멈춘다.
use crate::cmds::CmdOut;
use crate::glob::matches;
use crate::parse::{Compound, Part, Pattern, Script, Word, is_name};
use crate::session::{Session, truncate};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// 한 줄에서 실행하는 명령과 반복의 상한, 그리고 시간 상한.
const MAX_STEPS: usize = 10_000;
const MAX_TIME: Duration = Duration::from_secs(2);
/// 함수가 함수를 부르는 깊이, 복합 명령이 겹쳐 도는 깊이.
const MAX_CALLS: usize = 16;
const MAX_NEST: usize = 48;
const MAX_FUNCS: usize = 64;
/// 한 줄에서 가짜 서버·DB에 묻는 횟수. 반복·함수·별명으로 보스를 무차별 대입하지 못하게(`xargs`와 같은 한도).
const MAX_SERVER_RUNS: usize = 20;

/// 안쪽 명령들을 건너뛰게 하는 것.
pub(crate) enum Ctl {
    Break(usize),
    Continue(usize),
    Return,
    /// 상한을 넘었다. 줄 끝까지 아무것도 하지 않는다.
    Abort,
}

impl Session {
    pub(crate) fn start_line_budget(&mut self) {
        (self.steps, self.started) = (0, Instant::now());
        (self.ctl, self.depth, self.loops, self.calls) = (None, 0, 0, 0);
    }

    fn abort(&mut self, why: &str) {
        self.screen.push_str(&format!(
            "bash: {why}\n  → 여기서 멈췄어요. 반복이 끝나는 조건을 확인해 주세요.\n"
        ));
        (self.status, self.failed) = (130, true);
        self.ctl = Some(Ctl::Abort);
    }

    /// 명령 하나나 반복 한 번을 센다. 더 가도 되면 참.
    pub(crate) fn tick(&mut self) -> bool {
        if matches!(self.ctl, Some(Ctl::Abort)) {
            return false;
        }
        self.steps += 1;
        if self.steps > MAX_STEPS {
            self.abort(&format!(
                "한 줄에서 명령을 {MAX_STEPS}번까지만 실행할 수 있어요"
            ));
        } else if self.started.elapsed() > MAX_TIME {
            self.abort("한 줄이 2초 넘게 돌았어요");
        }
        self.ctl.is_none()
    }

    /// 서버에 묻기 전에 센다. 물어도 되면 참.
    pub(crate) fn may_ask_server(&mut self, name: &str) -> bool {
        let name = name.rsplit('/').next().unwrap_or(name);
        if !matches!(name, "curl" | "sqlite3") {
            return true;
        }
        self.server_runs += 1;
        if self.server_runs <= MAX_SERVER_RUNS {
            return true;
        }
        self.abort(&format!(
            "{name}는 한 줄에서 {MAX_SERVER_RUNS}번까지만 부를 수 있어요"
        ));
        false
    }

    fn say(&mut self, message: &str, code: i32) {
        self.screen.push_str(message);
        (self.status, self.failed) = (code, true);
    }

    /// 안쪽 목록을 돈다. `capture`면 표준 출력을 돌려주고, 아니면 화면에 차례로 쌓는다.
    fn body(&mut self, list: &Script, capture: bool, out: &mut String) {
        let mut last = None;
        for p in list {
            if self.ctl.is_some() {
                break;
            }
            if self.skipped(p) {
                continue;
            }
            self.ran_from = self.ran.len();
            last = Some(self.ran_from);
            let text = self.pipeline(p, capture);
            let to = if capture { &mut *out } else { &mut self.screen };
            to.push_str(&text);
            let over = to.len() > self.limits.max_output;
            truncate(to, self.limits.max_output);
            self.cut |= over;
            self.update_goals();
        }
        // 복합 명령 전체를 채점할 때는 마지막에 돈 명령만 "방금 실행한 것"이다.
        if let Some(from) = last {
            self.ran_from = from;
        }
    }

    /// 조건 자리. 여기서 실패하는 것은 줄의 실패가 아니다.
    fn condition(&mut self, list: &Script, capture: bool, out: &mut String) -> bool {
        let failed = self.failed;
        self.body(list, capture, out);
        if !matches!(self.ctl, Some(Ctl::Abort)) {
            self.failed = failed;
        }
        self.status == 0
    }

    /// 반복 한 번 뒤의 `break`·`continue`. 더 돌면 참.
    fn again(&mut self) -> bool {
        match self.ctl.take() {
            None | Some(Ctl::Continue(1)) => true,
            Some(Ctl::Break(1)) => false,
            Some(Ctl::Break(n)) => {
                self.ctl = Some(Ctl::Break(n - 1));
                false
            }
            Some(Ctl::Continue(n)) => {
                self.ctl = Some(Ctl::Continue(n - 1));
                false
            }
            other => {
                self.ctl = other;
                false
            }
        }
    }

    pub(crate) fn compound(&mut self, c: &Compound, capture: bool) -> String {
        let mut out = String::new();
        if !self.tick() {
            return out;
        }
        if self.depth >= MAX_NEST {
            self.abort("명령이 너무 깊게 겹쳤어요");
            return out;
        }
        self.depth += 1;
        match c {
            Compound::Group(list) => self.body(list, capture, &mut out),
            Compound::Subshell(list) => {
                let outer = self.snapshot();
                self.body(list, capture, &mut out);
                if !matches!(self.ctl, Some(Ctl::Abort)) {
                    self.ctl = None;
                }
                self.restore(outer);
            }
            Compound::If { arms, otherwise } => {
                let mut taken = false;
                for (cond, body) in arms {
                    let yes = self.condition(cond, capture, &mut out);
                    if self.ctl.is_some() {
                        taken = true;
                        break;
                    }
                    if yes {
                        self.body(body, capture, &mut out);
                        taken = true;
                        break;
                    }
                }
                if !taken {
                    self.status = 0;
                    self.body(otherwise, capture, &mut out);
                }
            }
            Compound::While { until, cond, body } => {
                self.loops += 1;
                let mut status = 0;
                while self.tick() {
                    if self.condition(cond, capture, &mut out) == *until || self.ctl.is_some() {
                        break;
                    }
                    self.body(body, capture, &mut out);
                    status = self.status;
                    if !self.again() {
                        break;
                    }
                }
                self.loops -= 1;
                if !matches!(self.ctl, Some(Ctl::Abort)) {
                    self.status = status;
                }
            }
            Compound::For { var, words, body } => {
                let values = match words {
                    Some(words) => self.expand(words),
                    None => Ok(self.args.clone()),
                };
                match values {
                    Err(e) => self.say(&e, 1),
                    Ok(values) => {
                        self.status = 0;
                        self.loops += 1;
                        for value in values {
                            if !self.tick() {
                                break;
                            }
                            if let Err(e) = self.assign(var, value, false) {
                                self.say(&e, 1);
                                break;
                            }
                            self.body(body, capture, &mut out);
                            if !self.again() {
                                break;
                            }
                        }
                        self.loops -= 1;
                    }
                }
            }
            Compound::ForArith {
                init,
                cond,
                step,
                body,
            } => {
                self.loops += 1;
                let mut status = 0;
                if let Err(e) = self.arith(init) {
                    self.say(&e, 1);
                } else {
                    while self.tick() {
                        let go = if cond.trim().is_empty() {
                            Ok(1)
                        } else {
                            self.arith(cond)
                        };
                        match go {
                            Ok(0) => break,
                            Ok(_) => {}
                            Err(e) => {
                                self.say(&e, 1);
                                status = 1;
                                break;
                            }
                        }
                        self.body(body, capture, &mut out);
                        status = self.status;
                        if !self.again() {
                            break;
                        }
                        if let Err(e) = self.arith(step) {
                            self.say(&e, 1);
                            status = 1;
                            break;
                        }
                    }
                    if !matches!(self.ctl, Some(Ctl::Abort)) {
                        self.status = status;
                    }
                }
                self.loops -= 1;
            }
            Compound::Case { word, arms } => match self.expand_one(word) {
                Err(e) => self.say(&e, 1),
                Ok(value) => {
                    self.status = 0;
                    'arms: for (patterns, body) in arms {
                        for p in patterns {
                            let pattern = match self.pattern(p) {
                                Ok(p) => p,
                                Err(e) => {
                                    self.say(&e, 1);
                                    break 'arms;
                                }
                            };
                            if matches(&pattern, &value) {
                                self.body(body, capture, &mut out);
                                break 'arms;
                            }
                        }
                    }
                }
            },
            Compound::Arith(expr) => match self.arith(expr) {
                Ok(v) => {
                    self.status = i32::from(v == 0);
                    self.failed |= v == 0;
                }
                Err(e) => self.say(&e, 1),
            },
            Compound::Func { name, body } => {
                if self.funcs.len() >= MAX_FUNCS && !self.funcs.contains_key(name) {
                    self.say("bash: 함수가 너무 많아요.\n", 1);
                } else {
                    self.funcs.insert(name.clone(), body.clone());
                    self.status = 0;
                }
            }
        }
        self.depth -= 1;
        out
    }

    /// `case` 패턴, `${x%패턴}`: 따옴표 친 글자는 와일드카드가 아니다.
    pub(crate) fn pattern(&mut self, word: &Word) -> Result<Pattern, String> {
        let mut out = Pattern::new();
        for part in word {
            match part {
                Part::Text { text, quoted } => {
                    out.extend(text.chars().map(|c| (c, !quoted && "*?[".contains(c))));
                }
                other => {
                    let text = self.expand_one(&vec![other.clone()])?;
                    out.extend(text.chars().map(|c| (c, false)));
                }
            }
        }
        Ok(out)
    }

    /// 함수 호출. 인자는 `$1…`, `$@`, `$#`가 된다.
    pub(crate) fn call(&mut self, body: &Arc<Compound>, args: &[String], capture: bool) -> String {
        if self.calls >= MAX_CALLS {
            self.abort(&format!(
                "maximum function nesting level exceeded ({MAX_CALLS})"
            ));
            return String::new();
        }
        let outer = std::mem::replace(&mut self.args, args.to_vec());
        let loops = std::mem::take(&mut self.loops);
        self.locals.push(Vec::new());
        self.calls += 1;
        let out = self.compound(body, capture);
        if matches!(self.ctl, Some(Ctl::Return)) {
            self.ctl = None;
        }
        self.calls -= 1;
        for (name, old) in self.locals.pop().unwrap_or_default().into_iter().rev() {
            match old {
                Some(var) => self.vars.insert(name, var),
                None => self.vars.remove(&name),
            };
        }
        (self.args, self.loops) = (outer, loops);
        out
    }

    /// `break`, `continue`, `return`, `local`, `read`, `shift`. 그 밖의 이름이면 `None`.
    pub(crate) fn control(
        &mut self,
        name: &str,
        args: &[String],
        stdin: Option<&str>,
    ) -> Option<CmdOut> {
        let count = args.first().and_then(|a| a.parse::<usize>().ok());
        Some(match name {
            "break" | "continue" if self.loops == 0 => CmdOut {
                err: format!(
                    "bash: {name}: only meaningful in a `for', `while', or `until' loop\n  → {name}는 반복(for, while) 안에서만 써요.\n"
                ),
                ..CmdOut::default()
            },
            "break" | "continue" => {
                let n = count.unwrap_or(1).clamp(1, self.loops);
                self.ctl = Some(if name == "break" {
                    Ctl::Break(n)
                } else {
                    Ctl::Continue(n)
                });
                CmdOut::default()
            }
            "return" if self.calls == 0 => CmdOut::fail(
                "bash: return: can only `return' from a function or sourced script\n  → return은 함수 안에서만 써요.\n".into(),
                2,
            ),
            "return" => {
                self.ctl = Some(Ctl::Return);
                CmdOut {
                    code: count.map_or(self.status, |n| (n % 256) as i32),
                    ..CmdOut::default()
                }
            }
            "local" if self.calls == 0 => CmdOut::fail(
                "bash: local: can only be used in a function\n  → local은 함수 안에서만 써요.\n"
                    .into(),
                1,
            ),
            "local" => {
                let mut err = String::new();
                for arg in args {
                    let (var, value) = arg.split_once('=').unwrap_or((arg, ""));
                    if !is_name(var) {
                        err.push_str(&format!("bash: local: `{arg}': not a valid identifier\n"));
                        continue;
                    }
                    let old = self.vars.get(var).cloned();
                    if let Some(frame) = self.locals.last_mut() {
                        frame.push((var.to_string(), old));
                    }
                    if let Err(e) = self.assign(var, value.to_string(), false) {
                        err.push_str(&e);
                    }
                }
                CmdOut::done(String::new(), err, 1)
            }
            "shift" => {
                let n = count.unwrap_or(1);
                let ok = n <= self.args.len();
                if ok {
                    self.args.drain(..n);
                }
                CmdOut {
                    code: i32::from(!ok),
                    ..CmdOut::default()
                }
            }
            "read" => self.cmd_read(args, stdin),
            _ => return None,
        })
    }

    fn cmd_read(&mut self, args: &[String], stdin: Option<&str>) -> CmdOut {
        let names: Vec<&String> = args.iter().filter(|a| *a != "-r").collect();
        if let Some(bad) = names.iter().find(|n| !is_name(n)) {
            return CmdOut::fail(
                format!(
                    "bash: read: `{bad}': not a valid identifier\n  → 예: while read line; do echo $line; done < 파일\n"
                ),
                1,
            );
        }
        // 자기 입력(파이프, `<`)이 있으면 그 첫 줄, 없으면 감싼 복합 명령의 입력에서 한 줄.
        let (line, whole) = match (stdin, &mut self.input) {
            (Some(text), _) => match text.split_once('\n') {
                Some((line, _)) => (line.to_string(), true),
                None => (text.to_string(), false),
            },
            (None, Some((text, at))) => {
                let rest = &text[*at..];
                match rest.split_once('\n') {
                    Some((line, _)) => {
                        let line = line.to_string();
                        *at += line.len() + 1;
                        (line, true)
                    }
                    None => {
                        let line = rest.to_string();
                        *at = text.len();
                        (line, false)
                    }
                }
            }
            (None, None) => {
                return CmdOut::fail(
                    "read: 키보드로 답을 입력받는 기능은 없어요.\n  → 파일이나 파이프와 함께 써요. 예: while read line; do echo $line; done < 파일\n".into(),
                    1,
                );
            }
        };
        let blank = [' ', '\t'];
        if names.is_empty() {
            let _ = self.assign("REPLY", line.clone(), false);
        }
        let mut left = line.trim_matches(blank);
        for (i, name) in names.iter().enumerate() {
            let value = if i + 1 == names.len() {
                std::mem::take(&mut left)
            } else {
                let (word, tail) = left.split_once(blank).unwrap_or((left, ""));
                left = tail.trim_start_matches(blank);
                word
            };
            if let Err(e) = self.assign(name, value.to_string(), false) {
                return CmdOut::fail(e, 1);
            }
        }
        CmdOut {
            code: i32::from(!whole),
            ..CmdOut::default()
        }
    }
}
