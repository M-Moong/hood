//! 셸 한 줄 파서: 따옴표, 파이프 `|`, 리다이렉트 `>` `>>`, `&&`, `;`, 와일드카드 `*` `?`. 그 밖의 문법은 친절한 안내로 거절한다.

#[derive(Debug, PartialEq, Eq)]
pub struct Redirect {
    pub append: bool,
    pub target: String,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Stage {
    pub words: Vec<String>,
    pub redirect: Option<Redirect>,
    /// 와일드카드가 든 낱말: (`words` 안의 위치, 글자와 "따옴표 없는 `*` `?`인가").
    pub globs: Vec<(usize, Pattern)>,
}

pub type Pattern = Vec<(char, bool)>;

/// `&&`·`;`로 나뉜 한 덩어리.
#[derive(Debug, PartialEq, Eq)]
pub struct Pipeline {
    /// `&&` 뒤: 앞이 성공했을 때만 실행한다.
    pub and: bool,
    pub stages: Vec<Stage>,
}

#[derive(Default)]
struct Lexer {
    stages: Vec<Stage>,
    stage: Stage,
    word: Pattern,
    in_word: bool,
    /// 현재 낱말이 따옴표 없는 `~`로 시작했다.
    tilde: bool,
    /// `>`를 만났고 대상 낱말을 기다린다.
    pending: Option<bool>,
}

impl Lexer {
    fn end_word(&mut self, home: &str) -> Result<(), String> {
        if !self.in_word {
            return Ok(());
        }
        let mut pattern = std::mem::take(&mut self.word);
        if self.tilde && pattern.get(1).is_none_or(|c| c.0 == '/') {
            pattern.splice(..1, home.chars().map(|c| (c, false)));
        }
        let word: String = pattern.iter().map(|c| c.0).collect();
        let glob = pattern.iter().any(|c| c.1);
        self.in_word = false;
        self.tilde = false;
        match self.pending.take() {
            Some(_) if glob => {
                return Err("> 뒤에는 *, ? 없이 파일 이름 하나를 적어 주세요.".into());
            }
            Some(append) => {
                self.stage.redirect = Some(Redirect {
                    append,
                    target: word,
                });
            }
            None => {
                if glob {
                    self.stage.globs.push((self.stage.words.len(), pattern));
                }
                self.stage.words.push(word);
            }
        }
        Ok(())
    }

    fn end_stage(&mut self) -> Result<(), String> {
        if self.pending.is_some() {
            return Err("> 뒤에 파일 이름을 적어 주세요. 예: echo hi > memo.txt".into());
        }
        if self.stage.words.is_empty() {
            return Err("명령이 비어 있어요. |, >, &&, ;의 앞에는 명령이 있어야 해요.".into());
        }
        self.stages.push(std::mem::take(&mut self.stage));
        Ok(())
    }
}

fn unsupported(what: &str) -> String {
    format!("{what}은(는) 아직 지원하지 않아요. 명령을 한 번에 하나씩 입력해 보세요.")
}

/// 빈 줄이면 빈 목록. `home`은 `~`를 바꿀 경로.
pub fn parse(line: &str, home: &str) -> Result<Vec<Pipeline>, String> {
    let mut lx = Lexer::default();
    let (mut pipelines, mut and) = (Vec::new(), false);
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            ' ' | '\t' => lx.end_word(home)?,
            '\'' => {
                lx.in_word = true;
                loop {
                    match chars.next() {
                        Some('\'') => break,
                        Some(ch) => lx.word.push((ch, false)),
                        None => return Err("따옴표(')가 닫히지 않았어요.".into()),
                    }
                }
            }
            '"' => {
                lx.in_word = true;
                loop {
                    match chars.next() {
                        Some('"') => break,
                        Some('\\') if matches!(chars.peek(), Some('"' | '\\')) => {
                            lx.word.extend(chars.next().map(|ch| (ch, false)));
                        }
                        Some('$') => return Err(unsupported("변수($)")),
                        Some(ch) => lx.word.push((ch, false)),
                        None => return Err("따옴표(\")가 닫히지 않았어요.".into()),
                    }
                }
            }
            '\\' => {
                lx.in_word = true;
                lx.word.push((chars.next().unwrap_or('\\'), false));
            }
            '|' => {
                lx.end_word(home)?;
                if chars.peek() == Some(&'|') {
                    return Err(unsupported("||"));
                }
                lx.end_stage()?;
            }
            '>' => {
                lx.end_word(home)?;
                if lx.pending.is_some() || lx.stage.redirect.is_some() {
                    return Err("리다이렉트(>)는 한 명령에 하나만 쓸 수 있어요.".into());
                }
                let append = chars.peek() == Some(&'>');
                if append {
                    chars.next();
                }
                lx.pending = Some(append);
            }
            ';' | '&' if c == ';' || chars.peek() == Some(&'&') => {
                if c == '&' {
                    chars.next();
                }
                lx.end_word(home)?;
                lx.end_stage()?;
                let stages = std::mem::take(&mut lx.stages);
                pipelines.push(Pipeline { and, stages });
                and = c == '&';
            }
            // `a=1&b=2`를 따옴표 없이 친 경우.
            '&' if lx.in_word => {
                return Err("&는 셸에서 다른 뜻이에요. &가 든 주소나 값은 통째로 따옴표로 감싸세요. 예: curl -d 'a=1&b=2' 주소".into());
            }
            '<' | '&' | '`' | '(' | ')' => return Err(unsupported(&format!("'{c}'"))),
            '$' => return Err(unsupported("변수($)")),
            ch => {
                if !lx.in_word && ch == '~' {
                    lx.tilde = true;
                }
                lx.in_word = true;
                lx.word.push((ch, ch == '*' || ch == '?'));
            }
        }
    }
    lx.end_word(home)?;
    // 빈 줄이거나 `;`로 끝난 줄.
    if !and
        && lx.stages.is_empty()
        && lx.stage.words.is_empty()
        && lx.stage.redirect.is_none()
        && lx.pending.is_none()
    {
        return Ok(pipelines);
    }
    lx.end_stage()?;
    pipelines.push(Pipeline {
        and,
        stages: lx.stages,
    });
    Ok(pipelines)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words(line: &str) -> Vec<Vec<String>> {
        parse(line, "/home/u")
            .unwrap()
            .into_iter()
            .flat_map(|p| p.stages)
            .map(|s| s.words)
            .collect()
    }

    #[test]
    fn splits_words_and_quotes() {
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
        assert!(parse("   ", "/").unwrap().is_empty());
    }

    #[test]
    fn pipes_and_redirects() {
        assert_eq!(
            words("cat f | grep x|wc -l"),
            [vec!["cat", "f"], vec!["grep", "x"], vec!["wc", "-l"]]
        );
        let s = parse("echo hi>>out.txt", "/").unwrap().remove(0).stages;
        assert_eq!(s[0].words, ["echo", "hi"]);
        assert_eq!(
            s[0].redirect,
            Some(Redirect {
                append: true,
                target: "out.txt".into()
            })
        );
        let s = parse("echo '>' > a", "/").unwrap().remove(0).stages;
        assert_eq!(s[0].words, ["echo", ">"]);
        assert!(!s[0].redirect.as_ref().unwrap().append);
    }

    #[test]
    fn tilde_expands_only_when_unquoted_prefix() {
        assert_eq!(
            words("cd ~ ~/a '~' a~ ~x"),
            [["cd", "/home/u", "/home/u/a", "~", "a~", "~x"]]
        );
    }

    #[test]
    fn splits_on_and_and_semicolon() {
        let ands = |line| {
            let p = parse(line, "/").unwrap();
            p.iter().map(|p| p.and).collect::<Vec<_>>()
        };
        assert_eq!(ands("a && b ; c|d"), [false, true, false]);
        assert_eq!(ands("a;"), [false]);
        let s = parse("ls *.t '*' a\\?", "/").unwrap().remove(0).stages;
        assert_eq!(s[0].globs.iter().map(|g| g.0).collect::<Vec<_>>(), [1]);
    }

    #[test]
    fn bad_syntax_gets_a_korean_message() {
        for bad in [
            "echo 'x",
            "echo \"x",
            "| ls",
            "ls |",
            "ls | | wc",
            "echo >",
            "echo > a > b",
            "; ls",
            "ls ;;",
            "a &&",
            "&& a",
            "a && ; b",
            "echo > *.txt",
            "a || b",
            "cat < f",
            "echo $HOME",
            "echo \"$HOME\"",
            "a &",
            "echo `x`",
            "> f",
        ] {
            let e = parse(bad, "/").unwrap_err();
            assert!(e.contains(['요', '다']), "{bad}: {e}");
        }
        // 작은따옴표 안의 기호는 글자 그대로다.
        assert_eq!(words("echo '$ * ; |'"), [["echo", "$ * ; |"]]);
    }
}
