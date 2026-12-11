//! 진행도·설정 저장(rusqlite). Tauri에 의존하지 않는다 (docs/ARCHITECTURE.md §3).
use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

/// 순서대로 적용한다. `PRAGMA user_version` = 적용한 개수. 배포된 항목은 고치지 말고 뒤에 추가한다.
const MIGRATIONS: &[&str] = &[
    "
    CREATE TABLE completions (lesson_id TEXT PRIMARY KEY, completed_at INTEGER NOT NULL);
    CREATE TABLE recent (lesson_id TEXT PRIMARY KEY, viewed_at INTEGER NOT NULL);
    CREATE TABLE settings (key TEXT PRIMARY KEY, value TEXT NOT NULL);
",
    "CREATE TABLE lab_completions (lab_id TEXT PRIMARY KEY, completed_at INTEGER NOT NULL);",
    // 미션 흐름(ADR 0004): 예전 학습·실습 기록은 버리고 설정만 남긴다.
    "
    DROP TABLE completions;
    DROP TABLE recent;
    DROP TABLE lab_completions;
    CREATE TABLE mission_completions (
        mission_id TEXT PRIMARY KEY, completed_at INTEGER NOT NULL, assisted INTEGER NOT NULL
    );
",
    // 진행 중인 미션의 입력 기록(이어하기).
    "CREATE TABLE mission_runs (mission_id TEXT PRIMARY KEY, data TEXT NOT NULL);",
];

#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    #[error("DB 오류: {0}")]
    Db(#[from] rusqlite::Error),
    #[error("파일 오류: {0}")]
    Io(#[from] std::io::Error),
    #[error("JSON 오류: {0}")]
    Json(#[from] serde_json::Error),
    #[error("DB 스키마 버전 {0}은 이 앱보다 새 버전입니다")]
    NewerSchema(i64),
}

type Result<T> = std::result::Result<T, StoreError>;

/// 진행 화면 보기: 챕터 카드 / 노드 경로.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ProgressView {
    #[default]
    Cards,
    Path,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Settings {
    /// 화면 배율(%).
    pub zoom: u16,
    /// 이 필드가 없던 저장값도 읽는다.
    #[serde(default)]
    pub progress_view: ProgressView,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            zoom: 100,
            progress_view: ProgressView::default(),
        }
    }
}

/// 배율 이전의 다섯 단계 저장값(루트 글꼴 14~22px)을 같은 크기의 배율로 읽는다.
fn legacy_zoom(font_size: &str) -> Option<u16> {
    match font_size {
        "small" => Some(88),
        "medium" => Some(100),
        "large" => Some(113),
        "xlarge" => Some(125),
        "xxlarge" => Some(138),
        _ => None,
    }
}

/// 미션 하나의 완료 기록. `at`은 처음 완료한 시각(Unix epoch 밀리초).
#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Completion {
    pub mission_id: String,
    pub at: i64,
    /// 정답 힌트를 보지 않고 끝낸 적이 없다.
    pub assisted: bool,
}

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as i64)
}

pub struct Store {
    conn: Connection,
}

impl Store {
    pub fn open(path: &Path) -> Result<Self> {
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir)?;
        }
        let mut conn = Connection::open(path)?;
        migrate(&mut conn)?;
        Ok(Self { conn })
    }

    /// 처음 완료한 시각을 유지한다. 한 번이라도 힌트 없이 끝냈으면 "완료"로 남는다.
    pub fn complete_mission(&self, mission_id: &str, assisted: bool) -> Result<()> {
        self.conn.execute(
            "INSERT INTO mission_completions VALUES (?1, ?2, ?3)
             ON CONFLICT (mission_id) DO UPDATE SET assisted = MIN(assisted, excluded.assisted)",
            params![mission_id, now_ms(), assisted],
        )?;
        Ok(())
    }

    /// 최신순.
    pub fn completions(&self) -> Result<Vec<Completion>> {
        let mut stmt = self.conn.prepare(
            "SELECT mission_id, completed_at, assisted FROM mission_completions
             ORDER BY completed_at DESC, rowid DESC",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok(Completion {
                mission_id: r.get(0)?,
                at: r.get(1)?,
                assisted: r.get(2)?,
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    /// 진행 중인 미션 기록. 내용 형식은 호출자가 정한다.
    pub fn save_run(&self, mission_id: &str, data: &str) -> Result<()> {
        self.conn.execute(
            "INSERT OR REPLACE INTO mission_runs VALUES (?1, ?2)",
            [mission_id, data],
        )?;
        Ok(())
    }

    pub fn run(&self, mission_id: &str) -> Result<Option<String>> {
        Ok(self
            .conn
            .query_row(
                "SELECT data FROM mission_runs WHERE mission_id = ?1",
                [mission_id],
                |r| r.get(0),
            )
            .optional()?)
    }

    pub fn delete_run(&self, mission_id: &str) -> Result<()> {
        self.conn.execute(
            "DELETE FROM mission_runs WHERE mission_id = ?1",
            [mission_id],
        )?;
        Ok(())
    }

    /// 첫 실행 소개를 지나갔는가.
    pub fn intro_seen(&self) -> Result<bool> {
        Ok(self
            .conn
            .query_row(
                "SELECT 1 FROM settings WHERE key = 'intro_seen'",
                [],
                |_| Ok(()),
            )
            .optional()?
            .is_some())
    }

    pub fn set_intro_seen(&self) -> Result<()> {
        self.conn.execute(
            "INSERT OR REPLACE INTO settings VALUES ('intro_seen', '1')",
            [],
        )?;
        Ok(())
    }

    /// 이미 보여 준 보스 실패 멘트. 못 읽는 값은 없는 것으로 본다.
    pub fn used_fail_lines(&self) -> Result<Vec<String>> {
        let json: Option<String> = self
            .conn
            .query_row(
                "SELECT value FROM settings WHERE key = 'used_fail_lines'",
                [],
                |r| r.get(0),
            )
            .optional()?;
        Ok(json
            .and_then(|j| serde_json::from_str(&j).ok())
            .unwrap_or_default())
    }

    pub fn set_used_fail_lines(&self, lines: &[String]) -> Result<()> {
        self.conn.execute(
            "INSERT OR REPLACE INTO settings VALUES ('used_fail_lines', ?1)",
            [serde_json::to_string(lines)?],
        )?;
        Ok(())
    }

    pub fn settings(&self) -> Result<Settings> {
        let json: Option<String> = self
            .conn
            .query_row(
                "SELECT value FROM settings WHERE key = 'settings'",
                [],
                |r| r.get(0),
            )
            .optional()?;
        // 읽을 수 없는 값은 기본 설정으로 대신한다. 밝은 테마 제거 전 저장값의 `theme`는 버린다.
        Ok(json
            .and_then(|j| serde_json::from_str::<serde_json::Value>(&j).ok())
            .and_then(|mut v| {
                let o = v.as_object_mut()?;
                o.remove("theme");
                if let Some(old) = o.remove("fontSize") {
                    o.insert("zoom".into(), legacy_zoom(old.as_str()?)?.into());
                }
                serde_json::from_value::<Settings>(v).ok()
            })
            .map(|s| Settings {
                zoom: s.zoom.clamp(50, 200),
                ..s
            })
            .unwrap_or_default())
    }

    pub fn set_settings(&self, settings: Settings) -> Result<()> {
        self.conn.execute(
            "INSERT OR REPLACE INTO settings VALUES ('settings', ?1)",
            [serde_json::to_string(&settings)?],
        )?;
        Ok(())
    }

    /// `dir`에 새 JSON 파일을 쓰고 경로를 돌려준다. 기존 파일은 덮어쓰지 않는다.
    pub fn export(&self, dir: &Path) -> Result<PathBuf> {
        let at = now_ms();
        let data = serde_json::json!({
            "formatVersion": 2,
            "exportedAt": at,
            "missions": self.completions()?,
            "settings": self.settings()?,
        });
        fs::create_dir_all(dir)?;
        let path = dir.join(format!("hood-progress-{at}.json"));
        let file = fs::File::create_new(&path)?;
        serde_json::to_writer_pretty(file, &data)?;
        Ok(path)
    }

    /// 미션 기록과 설정(첫 실행 표시 포함)을 모두 지운다. 내보낸 파일은 남는다.
    pub fn reset(&mut self) -> Result<()> {
        let tx = self.conn.transaction()?;
        tx.execute_batch(
            "DELETE FROM mission_completions; DELETE FROM mission_runs; DELETE FROM settings;",
        )?;
        tx.commit()?;
        Ok(())
    }
}

fn migrate(conn: &mut Connection) -> Result<()> {
    let version: i64 = conn.query_row("PRAGMA user_version", [], |r| r.get(0))?;
    let done = usize::try_from(version)
        .ok()
        .filter(|v| *v <= MIGRATIONS.len())
        .ok_or(StoreError::NewerSchema(version))?;
    for (i, sql) in MIGRATIONS.iter().enumerate().skip(done) {
        let tx = conn.transaction()?;
        tx.execute_batch(sql)?;
        tx.pragma_update(None, "user_version", i as i64 + 1)?;
        tx.commit()?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("hood-test-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        dir
    }

    const LARGE: Settings = Settings {
        zoom: 113,
        progress_view: ProgressView::Cards,
    };

    #[test]
    fn data_survives_reopen() {
        let dir = temp("reopen");
        let db = dir.join("hood.db");
        let store = Store::open(&db).unwrap();
        assert!(!store.intro_seen().unwrap());
        store.set_intro_seen().unwrap();
        store.complete_mission("a", true).unwrap();
        let path = Settings {
            progress_view: ProgressView::Path,
            ..LARGE
        };
        store.set_settings(path).unwrap();
        let first = store.completions().unwrap();
        drop(store);

        let store = Store::open(&db).unwrap();
        assert_eq!(store.completions().unwrap(), first);
        assert!(store.intro_seen().unwrap());
        assert_eq!(store.settings().unwrap(), path);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn solo_replaces_assisted_but_not_the_other_way() {
        let dir = temp("assisted");
        let store = Store::open(&dir.join("hood.db")).unwrap();
        store.complete_mission("a", true).unwrap();
        let first = store.completions().unwrap()[0].at;
        store.complete_mission("a", false).unwrap();
        store.complete_mission("a", true).unwrap();
        let rows = store.completions().unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!((rows[0].at, rows[0].assisted), (first, false));
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn migration_drops_old_progress_and_keeps_settings() {
        let dir = temp("v2");
        let db = dir.join("hood.db");
        fs::create_dir_all(&dir).unwrap();
        let conn = Connection::open(&db).unwrap();
        for sql in &MIGRATIONS[..2] {
            conn.execute_batch(sql).unwrap();
        }
        conn.execute_batch(
            "INSERT INTO completions VALUES ('terminal-intro', 1);
             INSERT INTO recent VALUES ('terminal-intro', 1);
             INSERT INTO lab_completions VALUES ('terminal-basics', 1);
             INSERT INTO settings VALUES ('settings', '{\"fontSize\":\"large\"}');
             PRAGMA user_version = 2;",
        )
        .unwrap();
        drop(conn);

        let store = Store::open(&db).unwrap();
        assert_eq!(store.settings().unwrap(), LARGE);
        assert!(store.completions().unwrap().is_empty());
        assert!(!store.intro_seen().unwrap());
        let old: i64 = store
            .conn
            .query_row(
                "SELECT COUNT(*) FROM sqlite_master WHERE name IN ('completions', 'recent', 'lab_completions')",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(old, 0);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn legacy_theme_setting_is_ignored() {
        let dir = temp("legacy-theme");
        let store = Store::open(&dir.join("hood.db")).unwrap();
        store
            .conn
            .execute(
                "INSERT INTO settings VALUES ('settings', ?1)",
                [r#"{"theme":"light","fontSize":"large"}"#],
            )
            .unwrap();
        assert_eq!(store.settings().unwrap(), LARGE);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn migrates_once_and_rejects_newer_schema() {
        let dir = temp("migrate");
        let db = dir.join("hood.db");
        drop(Store::open(&db).unwrap());
        let store = Store::open(&db).unwrap();
        let version: i64 = store
            .conn
            .query_row("PRAGMA user_version", [], |r| r.get(0))
            .unwrap();
        assert_eq!(version, MIGRATIONS.len() as i64);
        store.conn.pragma_update(None, "user_version", 99).unwrap();
        drop(store);
        assert!(matches!(Store::open(&db), Err(StoreError::NewerSchema(99))));
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn export_then_reset() {
        let dir = temp("export");
        let mut store = Store::open(&dir.join("hood.db")).unwrap();
        store.complete_mission("m-a", false).unwrap();
        store.set_intro_seen().unwrap();
        store.set_settings(LARGE).unwrap();
        store.save_run("m-b", "{}").unwrap();
        let path = store.export(&dir.join("exports")).unwrap();
        let json: serde_json::Value =
            serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!(json["missions"][0]["missionId"], "m-a");
        assert_eq!(json["missions"][0]["assisted"], false);
        assert_eq!(json["settings"]["zoom"], 113);

        store.reset().unwrap();
        assert!(store.completions().unwrap().is_empty());
        assert!(store.run("m-b").unwrap().is_none());
        assert!(!store.intro_seen().unwrap());
        assert_eq!(store.settings().unwrap(), Settings::default());
        assert!(path.exists());
        fs::remove_dir_all(dir).unwrap();
    }
}
