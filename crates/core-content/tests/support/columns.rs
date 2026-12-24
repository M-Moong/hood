/// 화면의 `ls` 배치(`src/lib/screenText.ts`의 `columns`)를 예시 대조에 필요한 만큼만 옮긴 것.
/// 예시는 40칸 화면 기준이다. shortcut: 따옴표가 필요한 이름과 넓은 글자는 없다고 본다.
fn columns(marked: &str) -> String {
    const COLS: usize = 40;
    let mut parts = marked.split('\x1d');
    let mut out = parts.next().unwrap_or_default().to_owned();
    while let (Some(list), Some(rest)) = (parts.next(), parts.next()) {
        let names: Vec<&str> = list.split('\x1f').collect();
        assert!(
            names.iter().all(|n| n.is_ascii() && !n.contains([' ', '\''])),
            "{names:?}"
        );
        let (rows, widths) = (1..=names.len())
            .map(|rows| {
                let widths: Vec<usize> = names
                    .chunks(rows)
                    .map(|c| c.iter().map(|n| n.len()).max().unwrap_or(0) + 2)
                    .collect();
                (rows, widths)
            })
            .find(|(rows, w)| *rows == names.len() || w.iter().sum::<usize>() - 2 < COLS)
            .expect("빈 목록");
        for row in 0..rows {
            let mut line = String::new();
            for (col, name) in names.iter().skip(row).step_by(rows).enumerate() {
                let start: usize = widths[..col].iter().sum();
                line.push_str(&" ".repeat(start - line.len()));
                line.push_str(name);
            }
            if row > 0 {
                out.push('\n');
            }
            out.push_str(&line);
        }
        out.push_str(rest);
    }
    out
}
