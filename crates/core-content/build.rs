//! 저장소 `content/`의 모든 파일을 바이너리에 번들한다. 런타임에는 파일시스템을 읽지 않는다.
use std::{env, fs, path::Path};

fn walk(root: &Path, dir: &Path, out: &mut Vec<(String, String)>) {
    println!("cargo:rerun-if-changed={}", dir.display());
    for entry in fs::read_dir(dir).expect("content 디렉터리 읽기 실패") {
        let path = entry.expect("content 항목 읽기 실패").path();
        let name = path.file_name().unwrap().to_string_lossy();
        if name.starts_with('.') {
            continue;
        }
        if path.is_dir() {
            walk(root, &path, out);
        } else {
            let rel = path.strip_prefix(root).unwrap().to_string_lossy();
            out.push((rel.replace('\\', "/"), path.display().to_string()));
        }
    }
}

fn main() {
    let root = Path::new(&env::var("CARGO_MANIFEST_DIR").unwrap()).join("../../content");
    let mut files = Vec::new();
    walk(&root, &root, &mut files);
    files.sort();
    let body: String = files
        .iter()
        .map(|(rel, abs)| format!("({rel:?}, include_str!({abs:?})),\n"))
        .collect();
    let out = Path::new(&env::var("OUT_DIR").unwrap()).join("files.rs");
    fs::write(out, format!("&[\n{body}]")).expect("files.rs 쓰기 실패");
}
