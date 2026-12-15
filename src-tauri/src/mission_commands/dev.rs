//! 개발 빌드 전용 테스트 도구(docs/testing.md). release 빌드에는 모듈째 들어가지 않는다.
use super::{MissionState, Saved};
use crate::commands::{AppState, storage};
use serde::Serialize;
use tauri::State;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Seeded {
    /// 터미널 챕터의 마지막 일반 스테이지(STAGE 07).
    stage_id: String,
    boss_id: String,
    /// `play`일 때만: 입력하면 마지막 스테이지가 클리어되는 한 줄.
    last_line: Option<String>,
}

/// 마지막 일반 스테이지 앞까지 클리어 상태로 만든다. 설정(배율·보기)은 남긴다.
/// `play`면 마지막 스테이지를 정답 한 줄만 남긴 "이어하기" 상태로 둔다.
fn seed(app: &AppState, missions: &MissionState, play: bool) -> Result<Seeded, String> {
    let all = &missions.tracks[0].missions;
    let stages: Vec<_> = all.iter().filter(|m| !m.placement).collect();
    let (stage, done) = stages.split_last().ok_or("unknown_mission")?;
    let boss = all.iter().find(|m| m.placement).ok_or("unknown_mission")?;

    let mut store = app.store();
    let settings = store.settings().map_err(storage)?;
    store.reset().map_err(storage)?;
    store.set_settings(settings).map_err(storage)?;
    store.set_intro_seen().map_err(storage)?;
    for m in done {
        store.complete_mission(&m.id, false).map_err(storage)?;
    }

    let mut last_line = None;
    if play {
        let mut lines: Vec<String> = stage
            .goals
            .iter()
            .filter_map(|g| g.hint.as_ref())
            .flat_map(|h| h.answer.clone())
            .collect();
        last_line = lines.pop();
        let saved = Saved {
            lines,
            hints: vec![0; stage.goals.len()],
            ms: 0,
        };
        let json = serde_json::to_string(&saved).map_err(|_| "storage")?;
        store.save_run(&stage.id, &json).map_err(storage)?;
    }
    Ok(Seeded {
        stage_id: stage.id.clone(),
        boss_id: boss.id.clone(),
        last_line,
    })
}

#[tauri::command(async)]
pub fn dev_seed(
    app: State<'_, AppState>,
    missions: State<'_, MissionState>,
    play: bool,
) -> Result<Seeded, String> {
    seed(&app, &missions, play)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mission_commands::{input, start};

    #[test]
    fn seeded_last_stage_clears_with_one_line() {
        let dir = std::env::temp_dir().join(format!("hood-test-dev-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let app = AppState {
            store: core_progress::Store::open(&dir.join("hood.db"))
                .unwrap()
                .into(),
            export_dir: dir.join("exports"),
            log_dir: Default::default(),
            notice: None,
        };
        let missions = MissionState::new(
            core_content::bundled_tracks().unwrap(),
            core_content::bundled_fail_lines().unwrap(),
        );
        let seeded = seed(&app, &missions, true).unwrap();
        assert_eq!(app.store().completions().unwrap().len(), 6);

        let started = start(&app, &missions, &seeded.stage_id).unwrap();
        assert!(started.resumed);
        let line = seeded.last_line.unwrap();
        let reply = input(&app, &missions, &started.session, &line).unwrap();
        assert!(reply.result.is_some_and(|r| !r.assisted));
        assert_eq!(app.store().completions().unwrap().len(), 7);
        drop(app);
        std::fs::remove_dir_all(dir).unwrap();
    }
}
