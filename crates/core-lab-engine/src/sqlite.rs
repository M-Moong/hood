//! 흉내 낸 `sqlite3`. 미션 정의(`sqlite:`)의 메모리 표에만 묻는다. 진짜 SQLite도, 호스트 파일도 열지 않는다 (ADR 0002).
use crate::cmds::CmdOut;
use crate::opts::unsupported_opt;
use crate::session::Session;
use crate::sql::{Select, Table};
use crate::vfs;
use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SqliteDef {
    /// DB 파일로 치는 가상 파일의 절대 경로.
    pub file: String,
    pub tables: Vec<Table>,
}

pub(crate) const HELP: &str = "
이 미션의 가짜 DB에 묻기
  sqlite3 파일 .tables        표 이름 보기 (.schema는 열 이름까지)
  sqlite3 파일 \"SQL 문장\"   묻기 (예: sqlite3 shop.db \"SELECT * FROM menu\")
  SQL 문장 전체를 큰따옴표로 감싸세요. 그 안의 글자 값은 작은따옴표로 적어요.
  읽기(SELECT)만 돼요. 첫 줄은 열 이름이고 칸은 |로 나뉘어요.
";

impl Session {
    pub(crate) fn cmd_sqlite3(&self, args: &[String]) -> CmdOut {
        let Some(db) = &self.sqlite else {
            return CmdOut::default();
        };
        // 첫 줄의 열 이름은 늘 보여 주므로 -header는 받기만 하고, -noheader면 뺀다.
        let (opts, rest): (Vec<&String>, Vec<&String>) =
            args.iter().partition(|a| a.starts_with('-'));
        if let Some(opt) = opts
            .iter()
            .find(|o| !matches!(o.trim_start_matches('-'), "header" | "noheader"))
        {
            return CmdOut::fail(unsupported_opt("sqlite3", opt, ""), 1);
        }
        let header = !opts.iter().any(|o| o.ends_with("noheader"));
        let [file, query] = rest[..] else {
            return CmdOut::fail(
                "sqlite3: 파일 이름 하나, 그 뒤에 물을 말 하나를 적어 주세요.\n  → 문장 전체를 큰따옴표로 감싸세요. 예: sqlite3 shop.db \"SELECT * FROM menu\"\n".into(),
                1,
            );
        };
        let found = vfs::normalize(&self.cwd, file, self.limits.max_depth)
            .ok()
            .filter(|p| format!("/{}", p.join("/")) == db.file)
            .filter(|p| self.fs.get(p, &self.acc.cred(self.uid)).is_ok());
        if found.is_none() {
            return CmdOut::fail(
                format!(
                    "Error: unable to open database \"{file}\"\n  → 이 미션의 DB 파일은 {}예요. ls로 확인해 보세요.\n",
                    db.file
                ),
                1,
            );
        }
        if query == ".tables" {
            let names: Vec<&str> = db.tables.iter().map(|t| t.name.as_str()).collect();
            return CmdOut::ok(format!("{}\n", names.join("  ")));
        }
        if query == ".schema" {
            let tables: String = db
                .tables
                .iter()
                .map(|t| format!("CREATE TABLE {}({});\n", t.name, t.columns.join(", ")))
                .collect();
            return CmdOut::ok(tables);
        }
        if query.starts_with('.') {
            return CmdOut::fail(
                format!(
                    "sqlite3: {query}\n  → 점으로 시작하는 말은 .tables, .schema만 할 수 있어요.\n"
                ),
                1,
            );
        }
        match Select::parse(query).and_then(|s| s.run(&db.tables, &[])) {
            Err(e) => CmdOut::fail(format!("Error: {}\n", e.0), 1),
            // 진짜 sqlite3는 아무것도 내지 않는다. 안내는 파이프에 섞이지 않게 화면으로만 보낸다.
            Ok(found) if found.rows.is_empty() => CmdOut {
                err: "(맞는 줄이 없어요)\n".into(),
                ..CmdOut::default()
            },
            Ok(found) => {
                let lines: String = header
                    .then_some(&found.columns)
                    .into_iter()
                    .chain(&found.rows)
                    .map(|row| row.join("|") + "\n")
                    .collect();
                CmdOut::ok(lines)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{FileDef, LabDef, Limits};

    #[test]
    fn answers_only_for_its_own_file() {
        let mut def: LabDef = crate::tests::lab();
        let file = format!("{}/shop.db", def.cwd);
        def.files.push(FileDef {
            path: file.clone(),
            dir: false,
            content: String::new(),
            mode: None,
            owner: None,
            group: None,
        });
        def.sqlite = Some(SqliteDef {
            file,
            tables: vec![Table {
                name: "menu".into(),
                columns: vec!["name".into(), "price".into()],
                rows: vec![vec!["latte".into(), "5000".into()]],
            }],
        });
        let mut s = Session::new(&def, Limits::default()).unwrap();
        for (line, want) in [
            ("sqlite3 shop.db .tables", "menu\n"),
            (
                "sqlite3 shop.db .schema",
                "CREATE TABLE menu(name, price);\n",
            ),
            (
                r#"sqlite3 -noheader shop.db "SELECT name FROM menu""#,
                "latte\n",
            ),
            (
                r#"sqlite3 shop.db "SELECT * FROM menu""#,
                "name|price\nlatte|5000\n",
            ),
            (
                r#"sqlite3 ./shop.db "select price from menu where price > 9999""#,
                "(맞는 줄이 없어요)\n",
            ),
        ] {
            assert_eq!(s.run(line).text, want, "{line}");
        }
        for (line, want) in [
            (r#"sqlite3 /etc/passwd "SELECT 1""#, "unable to open"),
            ("sqlite3 shop.db .shell", ".tables, .schema만"),
            ("sqlite3 shop.db", "큰따옴표"),
            (r#"sqlite3 shop.db "DROP TABLE menu""#, "다루지 않는"),
            (
                r#"sqlite3 -column shop.db "SELECT 1""#,
                "옵션이에요: -column",
            ),
        ] {
            let r = s.run(line);
            assert!(r.failed && r.text.contains(want), "{line}: {}", r.text);
        }
        assert!(s.run("help").text.contains("sqlite3 파일 .tables"));
        assert_eq!(s.complete("sqli").insert, "te3 ");
        let mut plain = Session::new(&crate::tests::lab(), Limits::default()).unwrap();
        assert!(
            plain
                .run("sqlite3 shop.db .tables")
                .text
                .contains("command not found")
        );
    }
}
