//! tracing 설정과 로그 민감정보 마스킹. Tauri에 의존하지 않는다 (docs/ARCHITECTURE.md §3, §6, §7).
//!
//! 원칙: 로그에는 실습 입력 원문·경로·사용자 이름을 남기지 않는다. 호출하는 쪽은 오류 코드와 오류 값만 기록하고,
//! 사용자가 쓴 값은 `Redacted`로 감싼다. 그래도 새어 나가는 경로(OS 오류 문구 속 홈 경로 등)는 `Masker`가 출력 직전에 지운다.
//! 텔레메트리(외부 전송)는 없다. 로그는 표준 오류로만 나간다(로그 파일·내보내기는 Phase 7).
use std::{fmt, io};
use tracing_subscriber::fmt::MakeWriter;

/// 값을 로그에 넣을 때 쓰는 감싸개. `Display`·`Debug` 모두 내용을 숨긴다.
pub struct Redacted<T>(pub T);

impl<T> fmt::Display for Redacted<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("[redacted]")
    }
}

impl<T> fmt::Debug for Redacted<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("[redacted]")
    }
}

/// 홈 경로는 `~`로, 사용자 이름은 `<user>`로 바꾼다.
#[derive(Debug, Clone, Default)]
pub struct Masker {
    home: Option<String>,
    user: Option<String>,
}

fn is_word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

impl Masker {
    /// 빈 값과 `/`는 무시한다. 한두 글자 사용자 이름은 다른 낱말을 망가뜨리므로 홈 경로로만 가린다.
    pub fn new(home: Option<&str>, user: Option<&str>) -> Self {
        let keep = |s: &&str| !s.is_empty() && *s != "/";
        Self {
            home: home
                .filter(keep)
                .map(|h| h.trim_end_matches('/').to_string()),
            user: user.filter(keep).map(str::to_string),
        }
    }

    pub fn from_env() -> Self {
        let get = |k| std::env::var(k).ok();
        Self::new(get("HOME").as_deref(), get("USER").as_deref())
    }

    pub fn mask(&self, text: &str) -> String {
        let mut out = match &self.home {
            Some(h) if !h.is_empty() => text.replace(h.as_str(), "~"),
            _ => text.to_string(),
        };
        if let Some(u) = self.user.as_deref().filter(|u| u.chars().count() >= 3) {
            out = replace_word(&out, u, "<user>");
        }
        out
    }
}

/// 낱말 경계에서만 바꾼다(`alice`는 `alice`만, `malice`는 그대로).
fn replace_word(text: &str, word: &str, with: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(i) = rest.find(word) {
        let before = rest[..i].chars().next_back();
        let after = rest[i + word.len()..].chars().next();
        out.push_str(&rest[..i]);
        if before.is_some_and(is_word) || after.is_some_and(is_word) {
            out.push_str(word);
        } else {
            out.push_str(with);
        }
        rest = &rest[i + word.len()..];
    }
    out.push_str(rest);
    out
}

/// 쓰는 내용을 마스킹해서 안쪽 writer로 보낸다.
/// shortcut: tracing fmt는 이벤트 한 줄을 한 번의 `write_all`로 쓴다는 점에 기댄다. 쓰기가 쪼개지면 경계에 걸린 값은 못 지운다. 레이어를 바꾸면 줄 단위 버퍼링을 넣는다.
pub struct MaskingWriter<W> {
    inner: W,
    masker: Masker,
}

impl<W: io::Write> io::Write for MaskingWriter<W> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        let masked = self.masker.mask(&String::from_utf8_lossy(buf));
        self.inner.write_all(masked.as_bytes())?;
        Ok(buf.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        self.inner.flush()
    }
}

/// `MakeWriter`: 이벤트마다 `make`로 만든 writer를 마스킹으로 감싼다.
#[derive(Clone)]
pub struct MaskedMake<F> {
    make: F,
    masker: Masker,
}

impl<'a, F, W> MakeWriter<'a> for MaskedMake<F>
where
    F: Fn() -> W + 'static,
    W: io::Write,
{
    type Writer = MaskingWriter<W>;

    fn make_writer(&'a self) -> Self::Writer {
        MaskingWriter {
            inner: (self.make)(),
            masker: self.masker.clone(),
        }
    }
}

/// 마스킹을 거쳐 `make`가 주는 writer로 쓰는 구독자(테스트용으로도 쓴다).
pub fn subscriber<F, W>(masker: Masker, make: F) -> impl tracing::Subscriber + Send + Sync
where
    F: Fn() -> W + Send + Sync + 'static,
    W: io::Write,
{
    tracing_subscriber::fmt()
        .with_writer(MaskedMake { make, masker })
        .with_ansi(false)
        .with_target(false)
        .finish()
}

/// 앱 전체 로그를 표준 오류로 내보낸다. 이미 설정되어 있으면 아무것도 하지 않는다.
pub fn init() {
    let _ = tracing::subscriber::set_global_default(subscriber(Masker::from_env(), io::stderr));
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Arc, Mutex};

    #[derive(Clone, Default)]
    struct Buf(Arc<Mutex<Vec<u8>>>);

    impl io::Write for Buf {
        fn write(&mut self, b: &[u8]) -> io::Result<usize> {
            self.0.lock().unwrap().extend_from_slice(b);
            Ok(b.len())
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    fn logged(masker: Masker, f: impl FnOnce()) -> String {
        let buf = Buf::default();
        let b = buf.clone();
        tracing::subscriber::with_default(subscriber(masker, move || b.clone()), f);
        String::from_utf8(buf.0.lock().unwrap().clone()).unwrap()
    }

    #[test]
    fn home_path_and_user_name_are_masked() {
        let m = Masker::new(Some("/Users/alice"), Some("alice"));
        let out = logged(m, || {
            tracing::error!(
                error = "파일 오류: /Users/alice/Library/hood/hood.db (user alice)",
                "저장 실패"
            );
        });
        assert!(out.contains("~/Library/hood/hood.db"), "{out}");
        assert!(out.contains("<user>"), "{out}");
        assert!(!out.contains("alice") && !out.contains("/Users/"), "{out}");
    }

    #[test]
    fn user_name_masks_whole_words_only() {
        let m = Masker::new(None, Some("alice"));
        assert_eq!(
            m.mask("malice alice alice_b /home/alice/x"),
            "malice <user> alice_b /home/<user>/x"
        );
        // 너무 짧은 이름은 낱말을 망가뜨리지 않도록 건드리지 않는다.
        assert_eq!(
            Masker::new(None, Some("al")).mask("al and all"),
            "al and all"
        );
        assert_eq!(Masker::new(Some("/"), Some("")).mask("/a/b"), "/a/b");
    }

    #[test]
    fn redacted_values_never_reach_the_log() {
        let secret = "cat /etc/passwd ' OR '1'='1";
        let out = logged(Masker::default(), || {
            tracing::warn!(line = %Redacted(secret), dbg = ?Redacted(secret), "실습 입력 거절");
        });
        assert!(out.contains("[redacted]"), "{out}");
        assert!(!out.contains("passwd") && !out.contains("OR '1'"), "{out}");
    }

    #[test]
    fn unrelated_text_is_untouched() {
        let out = logged(Masker::new(Some("/Users/alice"), Some("alice")), || {
            tracing::info!("앱 시작");
        });
        assert!(out.contains("앱 시작"), "{out}");
    }

    /// 마스킹을 거치지 않는 출력(`println!` 등)은 앱 소스에 두지 않는다. 로그는 tracing으로만 남긴다.
    #[test]
    fn app_sources_do_not_bypass_the_log_layer() {
        let banned = [
            concat!("eprint", "ln!"),
            concat!("print", "ln!"),
            concat!("d", "bg!"),
        ];
        for (name, src) in [
            (
                "commands.rs",
                include_str!("../../../src-tauri/src/commands.rs"),
            ),
            (
                "mission_commands.rs",
                include_str!("../../../src-tauri/src/mission_commands.rs"),
            ),
            ("lib.rs", include_str!("../../../src-tauri/src/lib.rs")),
        ] {
            for token in banned {
                assert!(
                    !src.contains(token),
                    "{name}: 로그 레이어를 거치지 않는 {token}"
                );
            }
        }
    }
}
