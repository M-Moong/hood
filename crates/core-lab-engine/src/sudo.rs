//! `sudo`. 권한은 올리지 않는다: 뒤의 명령을 지금 사용자(rookie)로 그대로 실행한다.
use crate::cmds::CmdOut;
use crate::parse::is_name;
use crate::session::Session;

/// 관리자 권한이 있어야 되는 일이 막혔을 때 덧붙이는 안내. `  → ` 줄이라 화면에만 나온다.
pub(crate) const NOTE: &str =
    "  → 이 실습에서는 관리자 권한을 주지 않아요. sudo 없이 풀 수 있어요.\n";

const USAGE: &str = "\
usage: sudo -h | -K | -k | -V
usage: sudo -v [-ABkNnS] [-g group] [-h host] [-p prompt] [-u user]
usage: sudo -l [-ABkNnS] [-g group] [-h host] [-p prompt] [-U user] [-u user] [command [arg ...]]
usage: sudo [-ABbEHkNnPS] [-C num] [-D directory] [-g group] [-h host] [-p prompt] [-R directory] [-T timeout] [-u user] [VAR=value] [-i | -s] [command [arg ...]]
usage: sudo -e [-ABkNnS] [-C num] [-D directory] [-g group] [-h host] [-p prompt] [-R directory] [-T timeout] [-u user] file ...
";

/// 셸 안에만 있어 sudo가 실행 파일을 찾지 못하는 것.
const SHELL_ONLY: &[&str] = &[
    "cd", "export", "history", "help", "type", "unset", "alias", "unalias", "read", "break",
    "continue", "return", "local", "shift", "source", ".", ":",
];

/// 관리자 셸을 여는 것.
const SHELLS: &[&str] = &["su", "bash", "sh", "-bash"];

pub(crate) fn is_sudo(name: &str) -> bool {
    matches!(name, "sudo" | "/usr/bin/sudo" | "/bin/sudo")
}

impl Session {
    /// `sudo` 뒤의 낱말에서 옵션을 걷어 낸다. `Ok`는 실행할 명령, `Err`는 sudo가 직접 낸 결과.
    pub(crate) fn unsudo(&self, args: &[String]) -> Result<Vec<String>, CmdOut> {
        let user = self.acc.user_name(self.uid).unwrap_or("?").to_string();
        let shell = || {
            CmdOut::fail(
                format!(
                    "Sorry, user {user} is not allowed to execute '/bin/bash' as root on hoodlab.\n{NOTE}"
                ),
                1,
            )
        };
        let usage = || CmdOut::fail(USAGE.into(), 1);
        let (mut i, mut list, mut quiet) = (0, false, false);
        while let Some(a) = args.get(i) {
            if a == "--" {
                i += 1;
                break;
            }
            if let Some(long) = a.strip_prefix("--") {
                let (name, value) = long.split_once('=').map_or((long, false), |l| (l.0, true));
                match name {
                    "login" | "shell" => return Err(shell()),
                    "list" => list = true,
                    "help" => return Err(CmdOut::ok(USAGE.into())),
                    "preserve-env" | "non-interactive" | "set-home" | "stdin" => {}
                    "reset-timestamp" | "remove-timestamp" => quiet = true,
                    "user" | "group" | "prompt" => i += usize::from(!value),
                    _ => {
                        return Err(CmdOut::fail(
                            format!("sudo: unrecognized option '{a}'\n{USAGE}"),
                            1,
                        ));
                    }
                }
            } else if let Some(flags) = a.strip_prefix('-').filter(|f| !f.is_empty()) {
                for (at, c) in flags.char_indices() {
                    match c {
                        'i' | 's' => return Err(shell()),
                        'l' | 'v' => list = true,
                        'E' | 'n' | 'H' | 'S' | 'P' | 'b' => {}
                        'k' | 'K' => quiet = true,
                        'h' | 'V' if flags.len() == 1 => {
                            return Err(CmdOut::ok(USAGE.into()));
                        }
                        // 값을 받는 옵션: 붙여 썼으면 나머지가 값이고, 아니면 다음 낱말.
                        'u' | 'g' | 'p' | 'C' | 'D' | 'R' | 'T' => {
                            i += usize::from(at + 1 == flags.len());
                            break;
                        }
                        _ => {
                            return Err(CmdOut::fail(
                                format!("sudo: invalid option -- '{c}'\n{USAGE}"),
                                1,
                            ));
                        }
                    }
                }
            } else {
                break;
            }
            i += 1;
        }
        if list {
            return Err(CmdOut::fail(
                format!("Sorry, user {user} may not run sudo on hoodlab.\n{NOTE}"),
                1,
            ));
        }
        let mut rest = args.get(i..).unwrap_or_default();
        // `sudo 이름=값 명령`
        while rest
            .first()
            .is_some_and(|w| w.split_once('=').is_some_and(|(n, _)| is_name(n)))
        {
            rest = &rest[1..];
        }
        match rest.first().map(String::as_str) {
            None if quiet => Err(CmdOut::default()),
            None => Err(usage()),
            Some(name) if SHELLS.contains(&name) => Err(shell()),
            Some(name) if SHELL_ONLY.contains(&name) => Err(CmdOut::fail(
                format!(
                    "sudo: {name}: command not found\n  → 셸 안에만 있는 명령은 sudo로 실행할 수 없어요. sudo 없이 치세요.\n"
                ),
                1,
            )),
            Some(name) if is_sudo(name) => self.unsudo(&rest[1..]),
            Some(_) => Ok(rest.to_vec()),
        }
    }
}

/// 권한이 모자라 막힌 오류면 안내를 붙인다.
pub(crate) fn explain(err: &mut String) {
    if err.contains("Permission denied") || err.contains("Operation not permitted") {
        err.push_str(NOTE);
    }
}
