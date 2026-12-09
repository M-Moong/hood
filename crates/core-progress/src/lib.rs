//! 진행도·설정 저장(rusqlite). Tauri에 의존하지 않는다 (docs/ARCHITECTURE.md §3).
use rusqlite::{Connection, OptionalExtension, Row, params};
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

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FontSize {
    Small,
    #[default]
    Medium,
    Large,
    XLarge,
    XXLarge,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Settings {
    pub font_size: FontSize,
}

/// 레슨 하나의 기록. `at`은 Unix epoch 밀리초.
#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Entry {
    pub lesson_id: String,
    pub at: i64,
}

/// 실습 하나의 완료 기록. `at`은 Unix epoch 밀리초.
#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LabEntry {
    pub lab_id: String,
    pub at: i64,
}

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as i64)
}

fn entry(row: &Row) -> rusqlite::Result<Entry> {
    Ok(Entry {
        lesson_id: row.get(0)?,
        at: row.get(1)?,
    })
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

    /// 처음 완료한 시각을 유지한다.
    pub fn complete(&self, lesson_id: &str) -> Result<()> {
        self.conn.execute(
            "INSERT OR IGNORE INTO completions VALUES (?1, ?2)",
            params![lesson_id, now_ms()],
        )?;
        Ok(())
    }

    /// 실습을 완료로 기록한다. 처음 완료한 시각을 유지한다.
    pub fn complete_lab(&self, lab_id: &str) -> Result<()> {
        self.conn.execute(
            "INSERT OR IGNORE INTO lab_completions VALUES (?1, ?2)",
            params![lab_id, now_ms()],
        )?;
        Ok(())
    }

    /// 최신순.
    pub fn lab_completions(&self) -> Result<Vec<LabEntry>> {
        let mut stmt = self.conn.prepare(
            "SELECT lab_id, completed_at FROM lab_completions ORDER BY completed_at DESC, rowid DESC",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok(LabEntry {
                lab_id: r.get(0)?,
                at: r.get(1)?,
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    pub fn touch_recent(&self, lesson_id: &str) -> Result<()> {
        self.conn.execute(
            "INSERT OR REPLACE INTO recent VALUES (?1, ?2)",
            params![lesson_id, now_ms()],
        )?;
        Ok(())
    }

    fn entries(&self, sql: &str) -> Result<Vec<Entry>> {
        let mut stmt = self.conn.prepare(sql)?;
        let rows = stmt.query_map([], entry)?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    /// 최신순.
    pub fn completions(&self) -> Result<Vec<Entry>> {
        self.entries(
            "SELECT lesson_id, completed_at FROM completions ORDER BY completed_at DESC, rowid DESC",
        )
    }

    /// 최신순.
    pub fn recent(&self) -> Result<Vec<Entry>> {
        self.entries("SELECT lesson_id, viewed_at FROM recent ORDER BY viewed_at DESC, rowid DESC")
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
                v.as_object_mut()?.remove("theme");
                serde_json::from_value(v).ok()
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
            "formatVersion": 1,
            "exportedAt": at,
            "completions": self.completions()?,
            "recent": self.recent()?,
            "labCompletions": self.lab_completions()?,
            "settings": self.settings()?,
        });
        fs::create_dir_all(dir)?;
        let path = dir.join(format!("hood-progress-{at}.json"));
        let file = fs::File::create_new(&path)?;
        serde_json::to_writer_pretty(file, &data)?;
        Ok(path)
    }

    /// 완료 기록·실습 완료·최근 학습·설정을 모두 지운다. 내보낸 파일은 남는다.
    pub fn reset(&mut self) -> Result<()> {
        let tx = self.conn.transaction()?;
        tx.execute_batch("DELETE FROM completions; DELETE FROM recent; DELETE FROM settings; DELETE FROM lab_completions;")?;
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
        font_size: FontSize::Large,
    };

    #[test]
    fn data_survives_reopen() {
        let dir = temp("reopen");
        let db = dir.join("hood.db");
        let store = Store::open(&db).unwrap();
        store.complete("a").unwrap();
        let first = store.completions().unwrap();
        store.complete("a").unwrap();
        store.touch_recent("a").unwrap();
        store.touch_recent("b").unwrap();
        store.touch_recent("a").unwrap();
        store.set_settings(LARGE).unwrap();
        drop(store);

        let store = Store::open(&db).unwrap();
        assert_eq!(store.completions().unwrap(), first);
        let recent: Vec<_> = store
            .recent()
            .unwrap()
            .into_iter()
            .map(|e| e.lesson_id)
            .collect();
        assert_eq!(recent, ["a", "b"]);
        assert_eq!(store.settings().unwrap(), LARGE);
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
    fn lab_completion_keeps_first_time_and_survives_reopen() {
        let dir = temp("labs");
        let db = dir.join("hood.db");
        let store = Store::open(&db).unwrap();
        assert!(store.lab_completions().unwrap().is_empty());
        store.complete_lab("a").unwrap();
        store.complete_lab("b").unwrap();
        let first = store.lab_completions().unwrap();
        store.complete_lab("a").unwrap();
        assert_eq!(store.lab_completions().unwrap(), first);
        drop(store);
        let store = Store::open(&db).unwrap();
        assert_eq!(store.lab_completions().unwrap(), first);
        assert_eq!(first.len(), 2);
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
        store.complete("a").unwrap();
        store.complete_lab("lab-a").unwrap();
        store.touch_recent("a").unwrap();
        store.set_settings(LARGE).unwrap();
        let path = store.export(&dir.join("exports")).unwrap();
        let json: serde_json::Value =
            serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!(json["completions"][0]["lessonId"], "a");
        assert_eq!(json["labCompletions"][0]["labId"], "lab-a");
        assert_eq!(json["settings"]["fontSize"], "large");

        store.reset().unwrap();
        assert!(store.completions().unwrap().is_empty());
        assert!(store.lab_completions().unwrap().is_empty());
        assert!(store.recent().unwrap().is_empty());
        assert_eq!(store.settings().unwrap(), Settings::default());
        assert!(path.exists());
        fs::remove_dir_all(dir).unwrap();
    }
}
