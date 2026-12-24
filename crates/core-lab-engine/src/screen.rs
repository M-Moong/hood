//! 터미널 칸 전체를 쓰는 프로그램(less, man, more, nano). 여기서는 무엇을 열지와 저장만 다루고,
//! 키 처리와 화면 그리기는 화면 쪽(`src/lib/pager.ts`, `src/lib/nano.ts`)이 한다.
use crate::opts::{unsupported_opt, wants_help};
use crate::vfs::{self, Errno};
use crate::{Output, Session};

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Screen {
    Less {
        /// 아래 줄에 처음 보이는 이름. 파이프 입력이면 없다.
        name: Option<String>,
        text: String,
        numbers: bool,
        chop: bool,
    },
    More {
        text: String,
    },
    Nano {
        /// `File Name to Write:`에 채울 이름. 새 버퍼면 없다.
        name: Option<String>,
        text: String,
        message: String,
    },
}

/// 한 줄에서 열 수 있는 화면 수. 넘으면 내용을 그냥 보여 준다.
const MAX_SCREENS: usize = 4;

/// 저장 요청 줄의 시작. 키보드로 친 줄에는 제어 문자가 들어갈 수 없어 겹치지 않는다.
pub const SAVE: char = '\0';

impl Session {
    /// 출력이 화면으로 갈 때 `less`·`more`·`man`·`nano`를 연다. `None`이면 보통 명령으로 실행한다.
    /// `Some`이면 (종료 코드, 오류).
    pub(crate) fn open_screen(
        &mut self,
        name: &str,
        args: &[String],
        stdin: Option<&str>,
    ) -> Option<(i32, String)> {
        if !matches!(name, "less" | "more" | "man" | "nano")
            || wants_help(name, args)
            || self.screens.len() >= MAX_SCREENS
        {
            return None;
        }
        if name == "nano" {
            return Some(match self.open_nano(args, stdin.is_some()) {
                Ok(screen) => {
                    self.screens.push(screen);
                    self.note_ran(name, args, &[]);
                    (0, String::new())
                }
                Err(e) => (1, e),
            });
        }
        // `-N`은 화면에서 켜고 끌 수 있게 내용에 번호를 섞지 않는다.
        let has = |c: char| {
            args.iter()
                .any(|a| a.starts_with('-') && !a.starts_with("--") && a.contains(c))
        };
        let (numbers, chop) = (name == "less" && has('N'), name == "less" && has('S'));
        let plain: Vec<String> = args
            .iter()
            .filter_map(|a| {
                if name != "less" || !a.starts_with('-') || a.starts_with("--") || a == "-" {
                    return Some(a.clone());
                }
                let rest = a.replace('N', "");
                (rest != "-").then_some(rest)
            })
            .collect();
        let r = self.exec(name, &plain, stdin);
        if r.code != 0 {
            return Some((r.code, r.err));
        }
        let mut text = r.out;
        crate::session::truncate(&mut text, self.limits.max_output);
        let files: Vec<&String> = args.iter().filter(|a| !a.starts_with('-')).collect();
        self.screens.push(match name {
            "more" => Screen::More { text },
            "man" => Screen::Less {
                name: files
                    .iter()
                    .find(|a| a.parse::<u8>().is_err())
                    .map(|n| format!("Manual page {n}(1)")),
                text,
                numbers: false,
                chop: false,
            },
            _ => Screen::Less {
                name: files.first().map(|n| n.to_string()),
                text,
                numbers,
                chop,
            },
        });
        self.note_ran(name, args, &[]);
        Some((0, r.err))
    }

    fn open_nano(&mut self, args: &[String], piped: bool) -> Result<Screen, String> {
        if let Some(o) = args
            .iter()
            .find(|a| a.len() > 1 && a.starts_with(['-', '+']))
        {
            return Err(unsupported_opt("nano", o, ""));
        }
        if piped {
            return Err("Standard input is not a terminal\n  → nano는 파일 이름을 적어서 열어요. 예: nano memo.txt\n".into());
        }
        let Some(name) = args.first() else {
            return Ok(Screen::Nano {
                name: None,
                text: String::new(),
                message: String::new(),
            });
        };
        let cred = self.acc.cred(self.uid);
        let mut text = String::new();
        let mut keep = true;
        let message = match self
            .path_of(name)
            .map(|p| (self.fs.get(&p, &cred).map(|n| n.is_dir()), p))
        {
            Ok((Ok(true), _)) => {
                keep = false;
                format!("\"{name}\" is a directory")
            }
            Ok((Ok(false), p)) => match self.fs.read(&p, &cred) {
                Ok(t) => {
                    text = t.to_string();
                    if self.fs.writable(&p, &cred) {
                        let n = text.lines().count();
                        format!("Read {n} line{}", if n == 1 { "" } else { "s" })
                    } else {
                        format!("File '{name}' is unwritable")
                    }
                }
                Err(e) => format!("Error reading {name}: {}", e.en()),
            },
            Ok((Err(Errno::NoEnt), p)) => {
                let parent = &p[..p.len().saturating_sub(1)];
                if self.fs.get(parent, &cred).is_ok_and(|n| n.is_dir()) {
                    "New File".into()
                } else {
                    let dir = name.rsplit_once('/').map_or(".", |(d, _)| d);
                    format!("Directory '{dir}' does not exist")
                }
            }
            Ok((Err(e), _)) | Err(e) => format!("Error reading {name}: {}", e.en()),
        };
        Ok(Screen::Nano {
            name: keep.then(|| name.clone()),
            text,
            message,
        })
    }

    /// nano의 저장. `request`는 `이름\0내용`. 실패하면 nano가 보여 줄 문장을 돌려준다.
    pub(crate) fn save(&mut self, request: &str) -> Output {
        let fail = |text: String| Output {
            text,
            failed: true,
            ..Output::default()
        };
        let Some((name, text)) = request.split_once(SAVE) else {
            return fail("Error writing: invalid request".into());
        };
        let path = match name.strip_prefix("~/") {
            Some(rest) => format!("{}/{rest}", vfs::display(&self.home)),
            None => name.to_string(),
        };
        let cred = self.acc.cred(self.uid);
        let gid = self.acc.primary_gid(self.uid);
        match self
            .path_of(&path)
            .and_then(|p| self.fs.write(&p, text, false, &cred, gid))
        {
            Ok(()) => {
                self.update_goals();
                Output::default()
            }
            Err(e) => fail(format!("Error writing {name}: {}", e.en())),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Limits, Session};

    fn session() -> Session {
        let mut s = Session::new(&crate::tests::lab(), Limits::default()).unwrap();
        s.run("printf 'a\\nb\\n' > f.txt");
        s
    }

    fn less(name: Option<&str>, text: &str, numbers: bool, chop: bool) -> Screen {
        Screen::Less {
            name: name.map(str::to_string),
            text: text.into(),
            numbers,
            chop,
        }
    }

    #[test]
    fn pagers_open_only_when_output_reaches_the_screen() {
        let mut s = session();
        for (line, want) in [
            ("less f.txt", less(Some("f.txt"), "a\nb\n", false, false)),
            ("less -NS f.txt", less(Some("f.txt"), "a\nb\n", true, true)),
            ("less -N f.txt", less(Some("f.txt"), "a\nb\n", true, false)),
            ("cat f.txt | less", less(None, "a\nb\n", false, false)),
            (
                "more f.txt",
                Screen::More {
                    text: "a\nb\n".into(),
                },
            ),
        ] {
            let out = s.run(line);
            assert_eq!((out.text.as_str(), out.screens), ("", vec![want]), "{line}");
        }
        let man = s.run("man ls").screens;
        assert!(
            matches!(&man[..], [Screen::Less { name: Some(n), .. }] if n == "Manual page ls(1)")
        );
        for (line, text) in [
            ("less f.txt | head -n 1", "a\n"),
            ("more f.txt > g.txt; cat g.txt", "a\nb\n"),
            ("x=$(less f.txt); echo $x", "a b\n"),
        ] {
            let out = s.run(line);
            assert_eq!((out.text.as_str(), out.screens.len()), (text, 0), "{line}");
        }
        assert!(s.run("less nofile").screens.is_empty());
        assert!(s.run("less --help").screens.is_empty());
        let many = s.run("for i in 1 2 3 4 5 6; do less f.txt; done");
        assert_eq!(
            (many.screens.len(), many.text.as_str()),
            (4, "a\nb\na\nb\n")
        );
    }

    fn nano(s: &mut Session, line: &str) -> (Option<String>, String, String) {
        match s.run(line).screens.pop() {
            Some(Screen::Nano {
                name,
                text,
                message,
            }) => (name, text, message),
            other => panic!("{line}: {other:?}"),
        }
    }

    #[test]
    fn nano_opens_with_what_ubuntu_would_say() {
        let mut s = session();
        let some = |n: &str| Some(n.to_string());
        assert_eq!(nano(&mut s, "nano"), (None, "".into(), "".into()));
        assert_eq!(
            nano(&mut s, "nano f.txt"),
            (some("f.txt"), "a\nb\n".into(), "Read 2 lines".into())
        );
        assert_eq!(
            nano(&mut s, "nano new.txt"),
            (some("new.txt"), "".into(), "New File".into())
        );
        assert_eq!(nano(&mut s, "nano no/x").2, "Directory 'no' does not exist");
        assert_eq!(
            nano(&mut s, "nano docs"),
            (None, "".into(), "\"docs\" is a directory".into())
        );
        s.run("chmod 400 f.txt");
        assert_eq!(nano(&mut s, "nano f.txt").2, "File 'f.txt' is unwritable");
        s.run("chmod 000 f.txt");
        assert_eq!(
            nano(&mut s, "nano f.txt").2,
            "Error reading f.txt: Permission denied"
        );
        for bad in [
            "echo x | nano",
            "nano f.txt > g",
            "echo f.txt | xargs nano",
            "nano -w f.txt",
        ] {
            let out = s.run(bad);
            assert!(out.failed && out.screens.is_empty(), "{bad}: {}", out.text);
        }
        assert!(s.run("vim f.txt").text.contains("nano"));
    }

    #[test]
    fn saving_writes_like_any_other_command_and_respects_permissions() {
        let mut s = session();
        let save = |s: &mut Session, name: &str, text: &str| s.run(&format!("\0{name}\0{text}"));
        assert_eq!(
            save(&mut s, "~/new.txt", "한글\n둘째 줄\n"),
            Output::default()
        );
        assert_eq!(s.run("cat new.txt").text, "한글\n둘째 줄\n");
        s.run("chmod 400 f.txt");
        let denied = save(&mut s, "f.txt", "x\n");
        assert!(denied.failed);
        assert_eq!(denied.text, "Error writing f.txt: Permission denied");
        assert_eq!(s.run("cat f.txt").text, "a\nb\n");
        let big = "x".repeat(Limits::default().max_bytes + 1);
        assert!(save(&mut s, "big", &big).failed);
        // 저장은 명령 기록에 남지 않는다.
        assert!(!s.run("history").text.contains('\0'));
    }
}
