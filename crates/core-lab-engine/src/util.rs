//! `seq`, `nl`, `tac`, `rev`, `basename`·`dirname`, `diff`, `base64`, `xxd`, `strings`, `md5sum`·`sha256sum`.
use crate::cmds::{CmdOut, errline};
use crate::opts::getopt;
use crate::session::Session;

/// `diff`가 견주는 두 파일의 (줄 수 곱) 상한.
const MAX_DIFF: usize = 4_000_000;

fn missing_operand(cmd: &str, ko: &str) -> CmdOut {
    CmdOut::fail(
        format!("{cmd}: missing operand\nTry '{cmd} --help' for more information.\n  → {ko}\n"),
        1,
    )
}

fn basename(path: &str) -> &str {
    let trimmed = path.trim_end_matches('/');
    if trimmed.is_empty() {
        return if path.is_empty() { "" } else { "/" };
    }
    trimmed.rsplit('/').next().unwrap_or(trimmed)
}

fn dirname(path: &str) -> &str {
    let trimmed = path.trim_end_matches('/');
    if trimmed.is_empty() {
        return if path.is_empty() { "." } else { "/" };
    }
    match trimmed.rfind('/') {
        None => ".",
        Some(i) => match trimmed[..i].trim_end_matches('/') {
            "" => "/",
            dir => dir,
        },
    }
}

const B64: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

fn base64_encode(data: &[u8]) -> String {
    let mut out = String::new();
    for chunk in data.chunks(3) {
        let n = chunk
            .iter()
            .enumerate()
            .fold(0u32, |n, (i, b)| n | u32::from(*b) << (16 - 8 * i));
        for i in 0..4 {
            out.push(if i <= chunk.len() {
                char::from(B64[(n >> (18 - 6 * i) & 63) as usize])
            } else {
                '='
            });
        }
    }
    out
}

/// 풀린 바이트와, 끝까지 맞는 입력이었는가.
fn base64_decode(text: &str) -> (Vec<u8>, bool) {
    let (mut out, mut n, mut bits, mut count, mut pad) = (Vec::new(), 0u32, 0, 0, 0);
    for b in text.bytes().filter(|b| *b != b'\n') {
        if b == b'=' {
            pad += 1;
            count += 1;
            continue;
        }
        let Some(v) = B64.iter().position(|c| *c == b).filter(|_| pad == 0) else {
            return (out, false);
        };
        count += 1;
        n = n << 6 | v as u32;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((n >> bits) as u8);
            n &= (1 << bits) - 1;
        }
    }
    (out, count % 4 == 0 && pad <= 2)
}

fn md5(data: &[u8]) -> String {
    const S: [[u32; 4]; 4] = [
        [7, 12, 17, 22],
        [5, 9, 14, 20],
        [4, 11, 16, 23],
        [6, 10, 15, 21],
    ];
    let k: Vec<u32> = (1..=64)
        .map(|i| (f64::from(i).sin().abs() * 4_294_967_296.0) as u32)
        .collect();
    let mut state = [0x6745_2301u32, 0xefcd_ab89, 0x98ba_dcfe, 0x1032_5476];
    let mut msg = data.to_vec();
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend((data.len() as u64 * 8).to_le_bytes());
    for block in msg.as_chunks::<64>().0 {
        let words: Vec<u32> = block
            .as_chunks::<4>()
            .0
            .iter()
            .map(|w| u32::from_le_bytes([w[0], w[1], w[2], w[3]]))
            .collect();
        let [mut a, mut b, mut c, mut d] = state;
        for (i, ki) in k.iter().enumerate() {
            let (f, g) = match i / 16 {
                0 => ((b & c) | (!b & d), i),
                1 => ((d & b) | (!d & c), (5 * i + 1) % 16),
                2 => (b ^ c ^ d, (3 * i + 5) % 16),
                _ => (c ^ (b | !d), 7 * i % 16),
            };
            let next = a
                .wrapping_add(f)
                .wrapping_add(*ki)
                .wrapping_add(words[g])
                .rotate_left(S[i / 16][i % 4]);
            (a, d, c, b) = (d, c, b, b.wrapping_add(next));
        }
        for (s, v) in state.iter_mut().zip([a, b, c, d]) {
            *s = s.wrapping_add(v);
        }
    }
    state
        .iter()
        .flat_map(|w| w.to_le_bytes())
        .map(|b| format!("{b:02x}"))
        .collect()
}

fn sha256(data: &[u8]) -> String {
    // 둥근 상수는 소수의 세제곱근·제곱근의 소수 부분이다. 표로 둔다.
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];
    let mut state: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];
    let mut msg = data.to_vec();
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend((data.len() as u64 * 8).to_be_bytes());
    for block in msg.as_chunks::<64>().0 {
        let mut w = [0u32; 64];
        for (i, c) in block.as_chunks::<4>().0.iter().enumerate() {
            w[i] = u32::from_be_bytes([c[0], c[1], c[2], c[3]]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let mut v = state;
        for i in 0..64 {
            let [a, b, c, d, e, f, g, h] = v;
            let t1 = h
                .wrapping_add(e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25))
                .wrapping_add((e & f) ^ (!e & g))
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let t2 = (a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22))
                .wrapping_add((a & b) ^ (a & c) ^ (b & c));
            v = [t1.wrapping_add(t2), a, b, c, d.wrapping_add(t1), e, f, g];
        }
        for (s, x) in state.iter_mut().zip(v) {
            *s = s.wrapping_add(x);
        }
    }
    state.iter().map(|w| format!("{w:08x}")).collect()
}

#[derive(Clone, Copy, PartialEq)]
enum Edit {
    Same,
    Del,
    Add,
}

/// 두 줄 목록의 차이: 앞에서부터 (종류, a의 위치, b의 위치).
fn edits(a: &[&str], b: &[&str]) -> Vec<(Edit, usize, usize)> {
    let (n, m) = (a.len(), b.len());
    let mut lcs = vec![0u32; (n + 1) * (m + 1)];
    let at = |i: usize, j: usize| i * (m + 1) + j;
    for i in (0..n).rev() {
        for j in (0..m).rev() {
            lcs[at(i, j)] = if a[i] == b[j] {
                lcs[at(i + 1, j + 1)] + 1
            } else {
                lcs[at(i + 1, j)].max(lcs[at(i, j + 1)])
            };
        }
    }
    let (mut out, mut i, mut j) = (Vec::new(), 0, 0);
    while i < n || j < m {
        if i < n && j < m && a[i] == b[j] {
            out.push((Edit::Same, i, j));
            (i, j) = (i + 1, j + 1);
        } else if i < n && (j == m || lcs[at(i + 1, j)] >= lcs[at(i, j + 1)]) {
            out.push((Edit::Del, i, j));
            i += 1;
        } else {
            out.push((Edit::Add, i, j));
            j += 1;
        }
    }
    out
}

fn diff_line(out: &mut String, mark: &str, line: &str) {
    out.push_str(mark);
    out.push_str(line);
    if !line.ends_with('\n') {
        out.push_str("\n\\ No newline at end of file\n");
    }
}

fn normal_diff(a: &[&str], b: &[&str], all: &[(Edit, usize, usize)]) -> String {
    let range = |from: usize, to: usize| {
        if to - from <= 1 {
            to.to_string()
        } else {
            format!("{},{to}", from + 1)
        }
    };
    let (mut out, mut k) = (String::new(), 0);
    while k < all.len() {
        if all[k].0 == Edit::Same {
            k += 1;
            continue;
        }
        let (i, j) = (all[k].1, all[k].2);
        let (mut dels, mut adds) = (0, 0);
        while let Some(e) = all.get(k).filter(|e| e.0 != Edit::Same) {
            if e.0 == Edit::Del {
                dels += 1;
            } else {
                adds += 1;
            }
            k += 1;
        }
        let kind = match (dels, adds) {
            (0, _) => 'a',
            (_, 0) => 'd',
            _ => 'c',
        };
        out.push_str(&format!(
            "{}{kind}{}\n",
            range(i, i + dels),
            range(j, j + adds)
        ));
        for line in &a[i..i + dels] {
            diff_line(&mut out, "< ", line);
        }
        if kind == 'c' {
            out.push_str("---\n");
        }
        for line in &b[j..j + adds] {
            diff_line(&mut out, "> ", line);
        }
    }
    out
}

fn unified_diff(a: &[&str], b: &[&str], all: &[(Edit, usize, usize)]) -> String {
    const CONTEXT: usize = 3;
    let changed: Vec<usize> = (0..all.len()).filter(|&k| all[k].0 != Edit::Same).collect();
    let mut out = String::new();
    let mut c = 0;
    while c < changed.len() {
        let mut last = c;
        while last + 1 < changed.len() && changed[last + 1] - changed[last] <= 2 * CONTEXT + 1 {
            last += 1;
        }
        let from = changed[c].saturating_sub(CONTEXT);
        let to = (changed[last] + CONTEXT + 1).min(all.len());
        let hunk = &all[from..to];
        let count = |skip: Edit| hunk.iter().filter(|e| e.0 != skip).count();
        let range = |start: usize, len: usize| match len {
            0 => format!("{start},0"),
            1 => (start + 1).to_string(),
            _ => format!("{},{len}", start + 1),
        };
        out.push_str(&format!(
            "@@ -{} +{} @@\n",
            range(hunk[0].1, count(Edit::Add)),
            range(hunk[0].2, count(Edit::Del))
        ));
        for &(kind, i, j) in hunk {
            match kind {
                Edit::Same => diff_line(&mut out, " ", a[i]),
                Edit::Del => diff_line(&mut out, "-", a[i]),
                Edit::Add => diff_line(&mut out, "+", b[j]),
            }
        }
        c = last + 1;
    }
    out
}

impl Session {
    pub(crate) fn cmd_seq(&self, args: &[String]) -> CmdOut {
        // 음수 인자가 옵션으로 읽히지 않게 직접 읽는다.
        let (mut sep, mut pad, mut nums) = ("\n".to_string(), false, Vec::new());
        let mut it = args.iter();
        while let Some(a) = it.next() {
            match a.as_str() {
                "-w" => pad = true,
                "-s" => match it.next() {
                    Some(s) => sep = s.clone(),
                    None => return missing_operand("seq", "-s 뒤에 구분자를 적어 주세요."),
                },
                s if s.starts_with("-s") => sep = s[2..].to_string(),
                s => match s.parse::<i64>() {
                    Ok(n) => nums.push((n, s.len())),
                    Err(_) if s.parse::<f64>().is_ok() => {
                        return CmdOut::fail(
                            "seq: 소수는 아직 지원하지 않아요.\n  → 정수로 적어 주세요. 예: seq 1 5\n".into(),
                            1,
                        );
                    }
                    Err(_) => {
                        return CmdOut::fail(
                            format!(
                                "seq: invalid floating point argument: ‘{s}’\nTry 'seq --help' for more information.\n  → 숫자를 적어 주세요. 예: seq 1 5\n"
                            ),
                            1,
                        );
                    }
                },
            }
        }
        let (first, step, last) = match nums[..] {
            [] => return missing_operand("seq", "어디까지 셀지 적어 주세요. 예: seq 5"),
            [l] => (1, 1, l.0),
            [f, l] => (f.0, 1, l.0),
            [f, s, l] => (f.0, s.0, l.0),
            _ => {
                return CmdOut::fail(
                    "seq: 숫자는 세 개까지예요.\n  → seq 처음 간격 끝\n".into(),
                    1,
                );
            }
        };
        if step == 0 {
            return CmdOut::fail(
                "seq: invalid Zero increment value: ‘0’\nTry 'seq --help' for more information.\n  → 간격은 0일 수 없어요.\n".into(),
                1,
            );
        }
        let width = if pad {
            first.to_string().len().max(last.to_string().len())
        } else {
            0
        };
        let (mut out, mut n) = (String::new(), first);
        while (step > 0 && n <= last) || (step < 0 && n >= last) {
            if !out.is_empty() {
                out.push_str(&sep);
            }
            out.push_str(&format!("{n:0width$}"));
            if out.len() > self.limits.max_output {
                break;
            }
            let Some(next) = n.checked_add(step) else {
                break;
            };
            n = next;
        }
        if !out.is_empty() {
            out.push('\n');
        }
        CmdOut::ok(out)
    }

    pub(crate) fn cmd_nl(&self, args: &[String], stdin: Option<&str>) -> CmdOut {
        let opts = match getopt("nl", args, "", "b", &[("body-numbering", 'b')]) {
            Ok(o) => o,
            Err(e) => return CmdOut::fail(e, 1),
        };
        let all = match opts.value('b') {
            None | Some("t") => false,
            Some("a") => true,
            Some(v) => {
                return CmdOut::fail(
                    format!(
                        "nl: invalid body numbering style: ‘{v}’\n  → -ba 는 모든 줄, -bt 는 빈 줄 빼고 번호예요.\n"
                    ),
                    1,
                );
            }
        };
        let mut err = String::new();
        let inputs = match self.inputs("nl", &opts.rest, stdin, &mut err) {
            Ok(i) => i,
            Err(e) => return CmdOut::fail(e, 1),
        };
        let (mut out, mut n) = (String::new(), 0);
        for (_, text) in inputs {
            for line in text.split_inclusive('\n') {
                let body = line.strip_suffix('\n').unwrap_or(line);
                if all || !body.is_empty() {
                    n += 1;
                    out.push_str(&format!("{n:>6}\t{body}\n"));
                } else {
                    out.push_str("       \n");
                }
            }
        }
        CmdOut::done(out, err, 1)
    }

    pub(crate) fn cmd_tac(&self, cmd: &str, args: &[String], stdin: Option<&str>) -> CmdOut {
        let opts = match getopt(cmd, args, "", "", &[]) {
            Ok(o) => o,
            Err(e) => return CmdOut::fail(e, 1),
        };
        let mut err = String::new();
        let inputs = match self.inputs(cmd, &opts.rest, stdin, &mut err) {
            Ok(i) => i,
            Err(e) => return CmdOut::fail(e, 1),
        };
        if cmd == "rev" {
            // rev는 `rev: cannot open 이름: 이유` 꼴이다.
            for op in &opts.rest {
                err = err.replace(&format!("rev: {op}: "), &format!("rev: cannot open {op}: "));
            }
        }
        let mut out = String::new();
        for (_, text) in inputs {
            if cmd == "tac" {
                out.extend(text.split_inclusive('\n').rev());
            } else {
                for line in text.split_inclusive('\n') {
                    let body = line.strip_suffix('\n').unwrap_or(line);
                    out.extend(body.chars().rev());
                    if body.len() < line.len() {
                        out.push('\n');
                    }
                }
            }
        }
        CmdOut::done(out, err, 1)
    }

    pub(crate) fn cmd_basename(&self, args: &[String]) -> CmdOut {
        let long = [("multiple", 'a'), ("suffix", 's')];
        let opts = match getopt("basename", args, "a", "s", &long) {
            Ok(o) => o,
            Err(e) => return CmdOut::fail(e, 1),
        };
        let multiple = opts.has('a') || opts.has('s');
        let (names, suffix) = match (multiple, &opts.rest[..]) {
            (_, []) => return missing_operand("basename", "예: basename /var/log/auth.log"),
            (true, names) => (names, opts.value('s')),
            (false, [name]) => (std::slice::from_ref(name), None),
            (false, [name, suffix]) => (std::slice::from_ref(name), Some(suffix.as_str())),
            (false, [_, _, extra, ..]) => {
                return CmdOut::fail(
                    format!(
                        "basename: extra operand ‘{extra}’\nTry 'basename --help' for more information.\n  → 여러 개는 basename -a 로 물어요.\n"
                    ),
                    1,
                );
            }
        };
        let out = names
            .iter()
            .map(|p| {
                let base = basename(p);
                let cut = suffix
                    .filter(|s| *s != base)
                    .and_then(|s| base.strip_suffix(s))
                    .unwrap_or(base);
                format!("{cut}\n")
            })
            .collect();
        CmdOut::ok(out)
    }

    pub(crate) fn cmd_dirname(&self, args: &[String]) -> CmdOut {
        let opts = match getopt("dirname", args, "", "", &[]) {
            Ok(o) => o,
            Err(e) => return CmdOut::fail(e, 1),
        };
        if opts.rest.is_empty() {
            return missing_operand("dirname", "예: dirname /var/log/auth.log");
        }
        CmdOut::ok(
            opts.rest
                .iter()
                .map(|p| format!("{}\n", dirname(p)))
                .collect(),
        )
    }

    pub(crate) fn cmd_diff(&self, args: &[String], stdin: Option<&str>) -> CmdOut {
        let long = [("unified", 'u'), ("brief", 'q')];
        let opts = match getopt("diff", args, "uq", "", &long) {
            Ok(o) => o,
            Err(e) => return CmdOut::fail(e, 2),
        };
        let [left, right] = &opts.rest[..] else {
            let last = opts.rest.last().map_or("diff", String::as_str);
            return CmdOut::fail(
                format!(
                    "diff: missing operand after '{last}'\ndiff: Try 'diff --help' for more information.\n  → 견줄 파일 두 개를 적어 주세요. 예: diff 옛것.txt 새것.txt\n"
                ),
                2,
            );
        };
        let cred = self.cred();
        let mut err = String::new();
        let mut read = |name: &str| -> Option<String> {
            if name == "-" {
                return Some(stdin.unwrap_or_default().to_string());
            }
            match self.path(name).and_then(|p| self.fs.read(&p, &cred)) {
                Ok(t) => Some(t.to_string()),
                Err(e) => {
                    err.push_str(&errline("diff", name, &e));
                    None
                }
            }
        };
        let (Some(x), Some(y)) = (read(left), read(right)) else {
            return CmdOut::fail(err, 2);
        };
        if x == y {
            return CmdOut::default();
        }
        let differs = |out: String| CmdOut {
            out,
            code: 1,
            ..CmdOut::default()
        };
        if opts.has('q') {
            return differs(format!("Files {left} and {right} differ\n"));
        }
        let a: Vec<&str> = x.split_inclusive('\n').collect();
        let b: Vec<&str> = y.split_inclusive('\n').collect();
        if (a.len() + 1) * (b.len() + 1) > MAX_DIFF {
            return CmdOut::fail(
                "diff: 파일이 너무 길어서 견줄 수 없어요.\n  → head 로 줄여서 견줘 보세요.\n"
                    .into(),
                2,
            );
        }
        let all = edits(&a, &b);
        if opts.has('u') {
            let stamp = "2026-12-09 09:00:00.000000000 +0900";
            differs(format!(
                "--- {left}\t{stamp}\n+++ {right}\t{stamp}\n{}",
                unified_diff(&a, &b, &all)
            ))
        } else {
            differs(normal_diff(&a, &b, &all))
        }
    }

    pub(crate) fn cmd_base64(&self, args: &[String], stdin: Option<&str>) -> CmdOut {
        let long = [("decode", 'd'), ("wrap", 'w')];
        let opts = match getopt("base64", args, "d", "w", &long) {
            Ok(o) => o,
            Err(e) => return CmdOut::fail(e, 1),
        };
        let mut err = String::new();
        let inputs = match self.inputs("base64", &opts.rest, stdin, &mut err) {
            Ok(i) => i,
            Err(e) => return CmdOut::fail(e, 1),
        };
        let Some((_, text)) = inputs.first() else {
            return CmdOut::fail(err, 1);
        };
        if opts.has('d') {
            let (bytes, ok) = base64_decode(text);
            let err = if ok {
                String::new()
            } else {
                "base64: invalid input\n  → base64로 적힌 글이 아니에요. 잘리거나 다른 글자가 섞였는지 보세요.\n".into()
            };
            return CmdOut::done(String::from_utf8_lossy(&bytes).into_owned(), err, 1);
        }
        let wrap = match opts.value('w').map(str::parse::<usize>) {
            None => 76,
            Some(Ok(n)) => n,
            Some(Err(_)) => {
                return CmdOut::fail(
                    "base64: invalid wrap size\n  → -w 뒤에는 숫자를 적어요. -w 0 은 한 줄로.\n"
                        .into(),
                    1,
                );
            }
        };
        let encoded = base64_encode(text.as_bytes());
        if wrap == 0 {
            return CmdOut::ok(encoded);
        }
        let mut out = String::new();
        for chunk in encoded.as_bytes().chunks(wrap) {
            out.push_str(&String::from_utf8_lossy(chunk));
            out.push('\n');
        }
        CmdOut::ok(out)
    }

    pub(crate) fn cmd_xxd(&self, args: &[String], stdin: Option<&str>) -> CmdOut {
        let opts = match getopt("xxd", args, "pr", "", &[]) {
            Ok(o) => o,
            Err(e) => return CmdOut::fail(e, 1),
        };
        let mut err = String::new();
        let inputs = match self.inputs("xxd", &opts.rest, stdin, &mut err) {
            Ok(i) => i,
            Err(e) => return CmdOut::fail(e, 1),
        };
        let Some((_, text)) = inputs.first() else {
            return CmdOut::fail(err, 2);
        };
        if opts.has('r') {
            if !opts.has('p') {
                return CmdOut::fail(
                    "xxd: -r 은 -p 와 함께만 돼요.\n  → 예: echo 686f6f64 | xxd -r -p\n".into(),
                    1,
                );
            }
            let digits: Vec<u8> = text
                .chars()
                .filter_map(|c| c.to_digit(16).map(|d| d as u8))
                .collect();
            let bytes: Vec<u8> = digits
                .as_chunks::<2>()
                .0
                .iter()
                .map(|d| d[0] << 4 | d[1])
                .collect();
            return CmdOut::ok(String::from_utf8_lossy(&bytes).into_owned());
        }
        let mut out = String::new();
        let width = if opts.has('p') { 30 } else { 16 };
        for (row, chunk) in text.as_bytes().chunks(width).enumerate() {
            let hex: Vec<String> = chunk.iter().map(|b| format!("{b:02x}")).collect();
            if opts.has('p') {
                out.push_str(&hex.concat());
            } else {
                let groups: Vec<String> = hex.chunks(2).map(|g| g.concat()).collect();
                let seen: String = chunk
                    .iter()
                    .map(|b| {
                        if (0x20..0x7f).contains(b) {
                            char::from(*b)
                        } else {
                            '.'
                        }
                    })
                    .collect();
                out.push_str(&format!(
                    "{:08x}: {:<39}  {seen}",
                    row * width,
                    groups.join(" ")
                ));
            }
            out.push('\n');
            if out.len() > self.limits.max_output {
                break;
            }
        }
        CmdOut::ok(out)
    }

    pub(crate) fn cmd_strings(&self, args: &[String], stdin: Option<&str>) -> CmdOut {
        let opts = match getopt("strings", args, "a", "n", &[("bytes", 'n'), ("all", 'a')]) {
            Ok(o) => o,
            Err(e) => return CmdOut::fail(e, 1),
        };
        let min = match opts.value('n').map(str::parse::<usize>) {
            None => 4,
            Some(Ok(n)) if n > 0 => n,
            Some(_) => {
                return CmdOut::fail(
                    "strings: invalid minimum string length\n  → -n 뒤에는 1 이상의 숫자를 적어요.\n".into(),
                    1,
                );
            }
        };
        let mut err = String::new();
        let inputs = match self.inputs("strings", &opts.rest, stdin, &mut err) {
            Ok(i) => i,
            Err(e) => return CmdOut::fail(e, 1),
        };
        let mut out = String::new();
        for (_, text) in inputs {
            for run in text.split(|c: char| !(c == '\t' || (' '..='~').contains(&c))) {
                if run.len() >= min {
                    out.push_str(run);
                    out.push('\n');
                }
            }
        }
        CmdOut::done(out, err, 1)
    }

    pub(crate) fn cmd_sum(&self, cmd: &str, args: &[String], stdin: Option<&str>) -> CmdOut {
        let opts = match getopt(cmd, args, "", "", &[]) {
            Ok(o) => o,
            Err(e) => return CmdOut::fail(e, 1),
        };
        let mut err = String::new();
        let inputs = match self.inputs(cmd, &opts.rest, stdin, &mut err) {
            Ok(i) => i,
            Err(e) => return CmdOut::fail(e, 1),
        };
        let hash = if cmd == "md5sum" { md5 } else { sha256 };
        let out = inputs
            .iter()
            .map(|(name, text)| {
                let name = if name.is_empty() { "-" } else { name };
                format!("{}  {name}\n", hash(text.as_bytes()))
            })
            .collect();
        CmdOut::done(out, err, 1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hashes_and_base64_match_known_answers() {
        assert_eq!(md5(b""), "d41d8cd98f00b204e9800998ecf8427e");
        assert_eq!(md5(b"abc"), "900150983cd24fb0d6963f7d28e17f72");
        assert_eq!(
            sha256(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert_eq!(base64_encode(b"hood"), "aG9vZA==");
        assert_eq!(base64_decode("aG9vZA==\n"), (b"hood".to_vec(), true));
        assert!(!base64_decode("aG9v!").1);
    }
}
