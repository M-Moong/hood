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
    use crate::{bundled_fail_lines, bundled_tracks};

    /// 두 말투를 다 쓴 챕터. 챕터를 채우면 여기에 더한다.
    const DONE: &[&str] = &["terminal"];

    /// 백틱·굵은 글씨 안의 글(명령, 강조)은 말투가 달라도 같아야 한다.
    fn marked(text: &str) -> Vec<&str> {
        let mut found: Vec<&str> = text.split('`').skip(1).step_by(2).collect();
        found.extend(text.split("**").skip(1).step_by(2));
        found.sort_unstable();
        found
    }

    #[test]
    fn finished_chapters_have_every_line_in_every_tone() {
        let tones = bundled_tones().unwrap();
        let mut wanted = bundled_fail_lines().unwrap();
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
