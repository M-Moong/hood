//! 진행도·설정 저장(rusqlite). Tauri에 의존하지 않는다 (docs/ARCHITECTURE.md §3).
use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

/// 순서대로 적용한다. `PRAGMA user_version` = 적용한 개수. 배포된 항목은 고치지 말고 뒤에 추가한다.
/// 앞으로는 사용자 기록을 DROP·DELETE하는 마이그레이션 금지(3번은 공개 전의 예외).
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
    #[error("DB 파일이 손상됨")]
    Corrupt,
    #[error("가져올 수 없는 파일")]
    InvalidImport,
    #[error("지원하지 않는 내보내기 버전")]
    ImportVersion,
}

impl StoreError {
    /// 파일 자체가 깨진 경우만. 잠김·권한 오류는 멀쩡한 파일일 수 있어 뺀다.
    fn is_corrupt(&self) -> bool {
        use rusqlite::ErrorCode::{DatabaseCorrupt, NotADatabase};
        match self {
            Self::Corrupt => true,
            Self::Db(e) => matches!(e.sqlite_error_code(), Some(DatabaseCorrupt | NotADatabase)),
            _ => false,
        }
    }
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

/// HoodMan 말투: 원래 말투 / 친절한 선배 / 게임 진행자.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Tone {
    #[default]
    Hoodman,
    Senior,
    Host,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Settings {
    /// 화면 배율(%).
    pub zoom: u16,
    /// 이 필드가 없던 저장값도 읽는다.
    #[serde(default)]
    pub progress_view: ProgressView,
    #[serde(default)]
    pub tone: Tone,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            zoom: 100,
            progress_view: ProgressView::default(),
            tone: Tone::default(),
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
#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Completion {
    pub mission_id: String,
    pub at: i64,
    /// 정답 힌트를 보지 않고 끝낸 적이 없다.
    pub assisted: bool,
}

const EXPORT_VERSION: u64 = 2;
/// 가져오기 파일 크기 상한(바이트).
const MAX_IMPORT: usize = 1024 * 1024;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Export {
    #[serde(rename = "formatVersion")]
    _format_version: u64,
    #[serde(rename = "exportedAt")]
    _exported_at: i64,
    missions: Vec<Completion>,
    settings: Settings,
}

fn parse_import(json: &str) -> Result<Export> {
    let bad = |_| StoreError::InvalidImport;
    if json.len() > MAX_IMPORT {
        return Err(StoreError::InvalidImport);
    }
    let value: serde_json::Value = serde_json::from_str(json).map_err(bad)?;
    match value.get("formatVersion").and_then(|v| v.as_u64()) {
        Some(EXPORT_VERSION) => {}
        Some(_) => return Err(StoreError::ImportVersion),
        None => return Err(StoreError::InvalidImport),
    }
    let data: Export = serde_json::from_value(value).map_err(bad)?;
    let mut seen = std::collections::HashSet::new();
    let valid_id = |id: &str| {
        (1..=64).contains(&id.len())
            && id
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
    };
    if !data
        .missions
        .iter()
        .all(|m| valid_id(&m.mission_id) && m.at >= 0 && seen.insert(&m.mission_id))
    {
        return Err(StoreError::InvalidImport);
    }
    Ok(data)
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
        Self::init(Connection::open(path)?)
    }

    /// 파일을 못 열 때 앱이 안내 화면을 띄우기 위한 임시 저장소. 아무것도 남지 않는다.
    pub fn in_memory() -> Result<Self> {
        Self::init(Connection::open_in_memory()?)
    }

    fn init(mut conn: Connection) -> Result<Self> {
        migrate(&mut conn)?;
        Ok(Self { conn })
    }

    /// 손상된 파일이면 지우지 않고 백업 이름으로 옮긴 뒤 새로 시작한다. 옮긴 경로를 함께 돌려준다.
    /// 더 새 스키마를 포함한 다른 오류는 파일을 건드리지 않고 그대로 돌려준다.
    pub fn open_or_recover(path: &Path) -> Result<(Self, Option<PathBuf>)> {
        match Self::open(path) {
            Err(e) if e.is_corrupt() => {}
            other => return other.map(|s| (s, None)),
        }
        let with = |base: &Path, suffix: &str| {
            let mut name = base.as_os_str().to_owned();
            name.push(suffix);
            PathBuf::from(name)
        };
        let backup = with(path, &format!(".broken-{}", now_ms()));
        // 저널이 남아 있으면 새 DB에 적용되지 않게 함께 옮긴다. 본 파일보다 먼저 옮긴다.
        for suffix in ["-journal", "-wal", "-shm"] {
            let side = with(path, suffix);
            if side.exists() {
                fs::rename(side, with(&backup, suffix))?;
            }
        }
        fs::rename(path, &backup)?;
        Ok((Self::open(path)?, Some(backup)))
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
            "formatVersion": EXPORT_VERSION,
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

    /// `export` 형식의 내용으로 완료 기록과 설정을 덮어쓴다. 검증이나 저장이 실패하면 기존 기록은 그대로다.
    /// 파일에 없는 진행 중 입력 기록은 남긴다.
    pub fn import(&mut self, json: &str) -> Result<()> {
        let data = parse_import(json)?;
        let tx = self.conn.transaction()?;
        tx.execute("DELETE FROM mission_completions", [])?;
        // 파일은 최신순이다. 오래된 것부터 넣어 같은 시각의 순서를 지킨다.
        for m in data.missions.iter().rev() {
            tx.execute(
                "INSERT INTO mission_completions VALUES (?1, ?2, ?3)",
                params![m.mission_id, m.at, m.assisted],
            )?;
        }
        tx.execute(
            "INSERT OR REPLACE INTO settings VALUES ('settings', ?1)",
            [serde_json::to_string(&data.settings)?],
        )?;
        if !data.missions.is_empty() {
            tx.execute(
                "INSERT OR REPLACE INTO settings VALUES ('intro_seen', '1')",
                [],
            )?;
        }
        tx.commit()?;
        Ok(())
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
    let check: String = conn.query_row("PRAGMA quick_check(1)", [], |r| r.get(0))?;
    if check != "ok" {
        return Err(StoreError::Corrupt);
    }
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
        tone: Tone::Hoodman,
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
            tone: Tone::Host,
            ..LARGE
        };
        store.set_settings(path).unwrap();
        let first = store.completions().unwrap();
        drop(store);

        let store = Store::open(&db).unwrap();
        assert_eq!(store.completions().unwrap(), first);
        assert!(store.intro_seen().unwrap());
        assert_eq!(store.settings().unwrap(), path);
        // Windows는 열린 DB 파일이 있으면 폴더를 지우지 못한다(os error 32).
        drop(store);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn tone_survives_export_and_old_files_still_open() {
        let mut store = Store::in_memory().unwrap();
        // 말투가 없던 가져오기 파일.
        let old = r#"{"formatVersion":2,"exportedAt":1,"missions":[],"settings":{"zoom":120}}"#;
        store.import(old).unwrap();
        assert_eq!(store.settings().unwrap().tone, Tone::Hoodman);
        assert_eq!(store.settings().unwrap().zoom, 120);

        let host = Settings {
            tone: Tone::Host,
            ..LARGE
        };
        store.set_settings(host).unwrap();
        let dir = temp("tone");
        let file = fs::read_to_string(store.export(&dir).unwrap()).unwrap();
        store.reset().unwrap();
        store.import(&file).unwrap();
        assert_eq!(store.settings().unwrap(), host);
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
        drop(store);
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
        drop(store);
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
        drop(store);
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
    fn corrupt_file_is_kept_as_backup_and_replaced() {
        let dir = temp("corrupt");
        let db = dir.join("hood.db");
        fs::create_dir_all(&dir).unwrap();
        fs::write(&db, b"not a database, but the user's file").unwrap();
        let (store, backup) = Store::open_or_recover(&db).unwrap();
        assert!(store.completions().unwrap().is_empty());
        assert_eq!(
            fs::read(backup.unwrap()).unwrap(),
            b"not a database, but the user's file"
        );

        // 머리말은 멀쩡하고 안쪽 페이지만 깨진 경우.
        store.complete_mission("a", false).unwrap();
        drop(store);
        let mut bytes = fs::read(&db).unwrap();
        bytes[4096..].fill(0xAB);
        fs::write(&db, &bytes).unwrap();
        let (_, backup) = Store::open_or_recover(&db).unwrap();
        assert_eq!(fs::read(backup.unwrap()).unwrap(), bytes);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn newer_schema_is_left_untouched() {
        let dir = temp("newer");
        let db = dir.join("hood.db");
        let store = Store::open(&db).unwrap();
        store.conn.pragma_update(None, "user_version", 99).unwrap();
        drop(store);
        let before = fs::read(&db).unwrap();
        assert!(matches!(
            Store::open_or_recover(&db),
            Err(StoreError::NewerSchema(99))
        ));
        assert_eq!(fs::read(&db).unwrap(), before);
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 1);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn import_restores_an_export_and_bad_input_changes_nothing() {
        let dir = temp("import");
        let old = Store::open(&dir.join("old.db")).unwrap();
        old.complete_mission("m-a", false).unwrap();
        old.complete_mission("m-b", true).unwrap();
        old.set_settings(LARGE).unwrap();
        let json = fs::read_to_string(old.export(&dir).unwrap()).unwrap();

        let mut store = Store::open(&dir.join("new.db")).unwrap();
        store.complete_mission("m-z", false).unwrap();
        let before = store.completions().unwrap();
        let dup = r#"{"missionId":"x","at":1,"assisted":false}"#;
        for bad in [
            "",
            "{}",
            "[1]",
            &json.replace("m-a", "M A"),
            &json.replace("\"zoom\"", "\"zooom\""),
            &format!(
                r#"{{"formatVersion":2,"exportedAt":1,"missions":[{dup},{dup}],"settings":{{"zoom":100}}}}"#
            ),
            &" ".repeat(MAX_IMPORT + 1),
        ] {
            assert!(
                matches!(store.import(bad), Err(StoreError::InvalidImport)),
                "{bad:.80}"
            );
        }
        let newer = json.replace("\"formatVersion\": 2", "\"formatVersion\": 3");
        assert!(matches!(
            store.import(&newer),
            Err(StoreError::ImportVersion)
        ));
        assert_eq!(store.completions().unwrap(), before);

        store.import(&json).unwrap();
        assert_eq!(store.completions().unwrap(), old.completions().unwrap());
        assert_eq!(store.settings().unwrap(), LARGE);
        assert!(store.intro_seen().unwrap());
        drop((old, store));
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
        drop(store);
        fs::remove_dir_all(dir).unwrap();
    }
}
