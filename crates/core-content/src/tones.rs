//! HoodMan의 다른 말투: `content/tones/*.yaml`. 원래 대사를 열쇠로 두 말투를 적는다.
//! 여기 없는 대사는 원래 말투로 보인다. 원래 대사(미션 파일)는 건드리지 않는다.
use crate::{ContentError, FILES, check_text, err, yaml};
use serde::Deserialize;
use std::collections::HashMap;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Voices {
    /// 원래 대사.
    line: String,
    /// 친절한 선배.
    pub senior: String,
    /// 게임 진행자.
    pub host: String,
}

/// 끝 줄바꿈을 뗀 원래 대사 → 다른 말투.
pub fn bundled_tones() -> Result<HashMap<String, Voices>, ContentError> {
    let mut all = HashMap::new();
    for &(file, text) in FILES.iter().filter(|(file, _)| file.starts_with("tones/")) {
        for v in yaml::<Vec<Voices>>(file, text)? {
            check_text(file, "senior", &v.senior)?;
            check_text(file, "host", &v.host)?;
            let key = v.line.trim_end().to_string();
            if all.insert(key, v).is_some() {
                return Err(err(file, "겹치는 line이 있습니다"));
            }
        }
    }
    Ok(all)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ROOT_DENIED, bundled_fail_lines, bundled_tracks};

    /// 두 말투를 다 쓴 챕터. 챕터를 채우면 여기에 더한다.
    const DONE: &[&str] = &[
        "terminal", "network", "auth", "web", "sqli", "logs", "crypto", "server", "foothold",
    ];

    /// 백틱·굵은 글씨 안의 글(명령, 강조)은 말투가 달라도 같아야 한다.
    fn marked(text: &str) -> Vec<&str> {
        let mut found: Vec<&str> = text.split('`').skip(1).step_by(2).collect();
        found.extend(text.split("**").skip(1).step_by(2));
        found.sort_unstable();
        found
    }

    /// 파일 이름·경로·명령·숫자처럼 문제를 푸는 데 쓰는 영문·숫자 낱말.
    fn facts(text: &str) -> impl Iterator<Item = &str> {
        text.split(|c: char| !c.is_ascii_graphic())
            .map(|w| w.trim_matches(|c| ".,!?'\"():;`*".contains(c)))
            .filter(|w| w.contains(|c: char| c.is_ascii_alphanumeric()))
    }

    /// 그 인물이 쓰지 않는 말 (docs/tone.md).
    const VILLAIN_NEVER: &[&str] = &["녀석", "겁쟁이", "패배자", "햇병아리", "도전자", "따위"];
    const SENIOR_NEVER: &[&str] = &[
        "애송이",
        "도전자",
        "후훗",
        "크크",
        "크하하",
        "큭",
        "호오",
        "…흥",
        "흥.",
        "흥,",
        "마왕",
    ];
    const HOST_NEVER: &[&str] = &[
        "애송이",
        "후훗",
        "크크",
        "크하하",
        "큭",
        "호오",
        "…흥",
        "흥.",
        "흥,",
        "마왕",
    ];

    fn assert_without(text: &str, words: &[&str]) {
        for word in words {
            assert!(!text.contains(word), "`{word}`: {text}");
        }
    }

    #[test]
    fn each_tone_keeps_its_words_and_the_facts() {
        let common = bundled_fail_lines().unwrap();
        for (line, v) in &bundled_tones().unwrap() {
            assert_without(&v.senior, SENIOR_NEVER);
            assert_without(&v.host, HOST_NEVER);
            // 공통 실패 멘트에는 문제의 사실이 없다.
            if common.contains(line) {
                continue;
            }
            for said in [&v.senior, &v.host] {
                let have: Vec<&str> = facts(said).collect();
                for fact in facts(line) {
                    assert!(have.contains(&fact), "`{fact}` 빠짐: {said}");
                }
            }
        }
    }

    #[test]
    fn original_lines_call_the_learner_one_name_and_app_text_has_no_character() {
        for line in bundled_fail_lines().unwrap() {
            assert_without(&line, VILLAIN_NEVER);
        }
        for line in ROOT_DENIED {
            assert_without(line, VILLAIN_NEVER);
        }
        // 힌트·목표·해설·개념 카드는 앱의 목소리: 부르는 말도 해라체 명령도 없다.
        let orders = [
            "해라", "봐라", "어라", "아라", "내라", "려라", "라라", "세라", "마라", "둬라", "써라",
            "쳐라", "와라", "워라", "겨라", "여라", "춰라", "혀라",
        ];
        for m in bundled_tracks().unwrap().iter().flat_map(|t| &t.missions) {
            for line in m.spoken() {
                assert_without(line, VILLAIN_NEVER);
            }
            let hints = m.goals.iter().filter_map(|g| g.hint.as_ref());
            let app = hints
                .flat_map(|h| [&h.direction, &h.command])
                .chain(m.goals.iter().map(|g| &g.text))
                .chain(&m.success.explain)
                .chain(m.cards.iter().map(|c| &c.body));
            for text in app {
                assert_without(text, SENIOR_NEVER);
                for order in orders {
                    for end in [".", "!"] {
                        assert!(!text.contains(&format!("{order}{end}")), "{}: {text}", m.id);
                    }
                }
            }
        }
    }

    #[test]
    fn finished_chapters_have_every_line_in_every_tone() {
        let tones = bundled_tones().unwrap();
        let mut wanted = bundled_fail_lines().unwrap();
        wanted.extend(ROOT_DENIED.map(str::to_string));
        let mut all = wanted.clone();
        for track in bundled_tracks().unwrap() {
            for m in &track.missions {
                if DONE.contains(&track.id.as_str()) {
                    wanted.extend(m.spoken().map(str::to_string));
                }
                all.extend(m.spoken().map(str::to_string));
            }
        }
        let missing: Vec<&str> = wanted
            .iter()
            .map(|l| l.trim_end())
            .filter(|l| !tones.contains_key(*l))
            .collect();
        assert!(missing.is_empty(), "다른 말투가 없는 대사: {missing:#?}");

        // 원래 대사를 고쳤는데 말투 파일이 옛 글이면 여기서 걸린다.
        let stale: Vec<&String> = tones
            .keys()
            .filter(|key| !all.iter().any(|l| l.trim_end() == *key))
            .collect();
        assert!(stale.is_empty(), "원래 대사에 없는 line: {stale:#?}");

        for (line, v) in &tones {
            assert_eq!(marked(line), marked(&v.senior), "{}", v.senior);
            assert_eq!(marked(line), marked(&v.host), "{}", v.host);
            // `!!`처럼 명령 속 느낌표는 빼고 센다.
            let said: String = v.host.split('`').step_by(2).collect();
            assert!(said.matches('!').count() <= 1, "{}", v.host);
        }
    }
}
