//! 흉내 낸 웹 서버와 `curl`. 응답은 미션 정의(`http:`)의 표에서 고를 뿐이고, 소켓·DNS·포트를 쓰지 않는다 (ADR 0002).
use crate::cmds::{CmdOut, write_errline};
use crate::def::LabError;
use crate::opts::unsupported_opt;
use crate::session::Session;
use crate::sql::{OUT_OF_LAB, Select, Table};
use serde::Deserialize;

/// DB에 묻는 응답. 줄이 나오면 응답의 `body`(`{rows}` 자리에 결과, 비어 있으면 결과만)를, 없으면 `empty`를 준다.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SqlRoute {
    /// `{이름}` 자리에 주소나 폼의 `이름=값`이 들어간다.
    pub query: String,
    pub tables: Vec<Table>,
    pub empty: String,
    /// 줄이 없을 때의 상태 코드. 없으면 응답의 `status`.
    pub empty_status: Option<u16>,
    /// 참이면 `'{이름}'` 자리를 `?`로 두고 값을 따로 묶는다(매개변수화 쿼리).
    #[serde(default)]
    pub bind: bool,
    /// 참이면 첫 줄만 쓴다(로그인처럼 맨 앞 한 명으로 처리).
    #[serde(default)]
    pub one: bool,
    /// 참이면 질문을 `X-Debug-Query` 헤더로, 오류 이유를 본문으로 흘린다.
    #[serde(default)]
    pub debug: bool,
}

/// 틀의 `{이름}` 자리를 값으로 채운 문장과, 묶을 값. 값 속의 `{…}`는 다시 채우지 않는다.
fn fill(route: &SqlRoute, inputs: &[(&str, &str)]) -> (String, Vec<String>) {
    let (mut sql, mut values) = (String::new(), Vec::new());
    let mut rest = route.query.as_str();
    while let Some((before, after)) = rest.split_once('{') {
        let Some((name, tail)) = after.split_once('}') else {
            break;
        };
        let value = inputs.iter().find(|p| p.0 == name).map_or("", |p| p.1);
        match before.strip_suffix('\'').zip(tail.strip_prefix('\'')) {
            Some((before, tail)) if route.bind => {
                sql.push_str(before);
                sql.push('?');
                values.push(value.to_string());
                rest = tail;
            }
            _ => {
                sql.push_str(before);
                sql.push_str(value);
                rest = tail;
            }
        }
    }
    sql.push_str(rest);
    (sql, values)
}

impl SqlRoute {
    /// (상태 코드, 덧붙일 헤더, 본문).
    fn answer(&self, r: &RouteDef, inputs: &[(&str, &str)]) -> (u16, Vec<String>, String) {
        let (sql, values) = fill(self, inputs);
        let mut headers = r.headers.clone();
        if self.debug {
            headers.push(format!("X-Debug-Query: {sql}"));
            if self.bind {
                headers.push(format!("X-Debug-Values: {}", values.join(" | ")));
            }
        }
        match Select::parse(&sql).and_then(|s| s.run(&self.tables, &values)) {
            Err(e) if self.debug => (500, without_cookies(headers), e.page()),
            Err(e) => {
                let mut body = "Internal Server Error\n".to_string();
                if e.0.contains(OUT_OF_LAB) {
                    body.push_str(&format!("(실습 안내: {})\n", e.0));
                }
                (500, without_cookies(headers), body)
            }
            Ok(found) if found.rows.is_empty() => (
                self.empty_status.unwrap_or(r.status),
                without_cookies(headers),
                self.empty.clone(),
            ),
            Ok(found) => {
                let take = if self.one { 1 } else { found.rows.len() };
                let rows: Vec<String> = found
                    .rows
                    .iter()
                    .take(take)
                    .map(|row| row.join(" | "))
                    .collect();
                let rows = rows.join("\n");
                let body = match r.body.as_str() {
                    "" => rows,
                    b => b.replace("{rows}", &rows),
                };
                (r.status, headers, body)
            }
        }
    }
}

/// 로그인에 실패했는데 번호표를 주면 안 된다.
fn without_cookies(mut headers: Vec<String>) -> Vec<String> {
    headers.retain(|h| !h.starts_with("Set-Cookie:"));
    headers
}

/// 주소창 방식(`%27`, `+`)으로 보낸 값만 푼다. 빈칸을 그대로 친 `-d` 본문은 글자 그대로다(`LIKE '%72'`).
fn decode(value: &str) -> String {
    if value.contains(' ') {
        return value.to_string();
    }
    let bytes = value.as_bytes();
    let (mut out, mut i) = (Vec::new(), 0);
    while i < bytes.len() {
        let hex = value
            .get(i + 1..i + 3)
            .filter(|h| bytes[i] == b'%' && h.bytes().all(|c| c.is_ascii_hexdigit()))
            .and_then(|h| u8::from_str_radix(h, 16).ok());
        match hex {
            Some(byte) => {
                out.push(byte);
                i += 3;
            }
            None => {
                out.push(if bytes[i] == b'+' { b' ' } else { bytes[i] });
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// 주소의 `%61`을 `a`로. `form`이면 `+`는 빈칸이다. 경로·쿼리·폼을 견줄 때 양쪽에 쓴다.
fn unquote(text: &str, form: bool) -> String {
    let bytes = text.as_bytes();
    let (mut out, mut i) = (Vec::new(), 0);
    while i < bytes.len() {
        let hex = text
            .get(i + 1..i + 3)
            .filter(|h| bytes[i] == b'%' && h.bytes().all(|c| c.is_ascii_hexdigit()))
            .and_then(|h| u8::from_str_radix(h, 16).ok());
        match hex {
            Some(byte) => {
                out.push(byte);
                i += 3;
            }
            None => {
                out.push(if form && bytes[i] == b'+' {
                    b' '
                } else {
                    bytes[i]
                });
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// `a=1&b=2`를 풀어서, 순서와 상관없이 견줄 수 있게.
fn fields(text: &str) -> Vec<String> {
    let mut all: Vec<String> = pairs(text, '&')
        .into_iter()
        .map(|p| unquote(p, true))
        .collect();
    all.sort_unstable();
    all
}

/// 요청 하나에 대한 응답. 위에서부터 처음 맞는 것을 쓴다.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RouteDef {
    /// `GET hood.lab/menu`. 주소에 `?`가 없으면 어떤 쿼리든, 있으면 그 쿼리(순서 무관)만 맞는다.
    pub on: String,
    /// 요청에 있어야 하는 헤더(`User-Agent: HoodPhone`). `Cookie`는 그 `이름=값`이 들어 있으면 된다.
    #[serde(default)]
    pub need: Vec<String>,
    /// 본문에 있어야 하는 폼 칸(`menu=americano`).
    #[serde(default)]
    pub form: Vec<String>,
    pub status: u16,
    #[serde(default)]
    pub headers: Vec<String>,
    #[serde(default)]
    pub body: String,
    /// 있으면 응답을 DB에 물어서 만든다 (SQL 트랙).
    pub sql: Option<SqlRoute>,
}

pub(crate) const HELP: &str = "
이 미션의 가짜 웹 서버에 말 걸기
  curl 주소           페이지 받기 (예: curl hood.lab/menu)
  curl -i 주소        상태 코드와 응답 헤더까지 보기
  curl -I 주소        상태 코드와 응답 헤더만 보기
  curl -v 주소        내가 보낸 요청까지 보기
  curl -H '이름: 값' 주소   요청 헤더를 붙이거나 바꾸기
  curl -d '이름=값&이름=값' 주소   폼 값을 POST로 보내기
  curl -b '이름=값' 주소    쿠키를 붙여 보내기
  curl -L 주소        옮겨 간 주소(301·302)까지 따라가기
  curl -o 파일 주소   응답을 파일에 저장 (> 파일 도 돼요)
  curl -c 파일 주소   받은 쿠키를 파일에 저장 (보낼 때는 -b 파일)
  -X 메서드, -s, -f, -G, --data-urlencode, -w '%{http_code}'도 돼요 (curl --help).
  주소에는 빈칸을 못 넣어요: %20으로 쓰거나 curl -G --data-urlencode 'q=값' 주소
  주소에 ?나 &가 있으면 따옴표로 감싸세요: curl 'hood.lab/search?q=latte'
";

struct Target<'a> {
    host: String,
    path: &'a str,
    query: Option<&'a str>,
}

fn target(url: &str) -> Target<'_> {
    let rest = url
        .strip_prefix("http://")
        .or_else(|| url.strip_prefix("https://"))
        .unwrap_or(url);
    let rest = rest.split('#').next().unwrap_or(rest);
    let (rest, query) = match rest.split_once('?') {
        Some((a, q)) => (a, Some(q)),
        None => (rest, None),
    };
    let (host, path) = match rest.find('/') {
        Some(i) => rest.split_at(i),
        None => (rest, "/"),
    };
    Target {
        host: host.to_lowercase(),
        path,
        query,
    }
}

fn pairs(text: &str, sep: char) -> Vec<&str> {
    let mut all: Vec<&str> = text
        .split(sep)
        .map(str::trim)
        .filter(|p| !p.is_empty())
        .collect();
    all.sort_unstable();
    all
}

fn header(line: &str) -> Option<(&str, &str)> {
    let (name, value) = line.split_once(':')?;
    (!name.trim().is_empty()).then(|| (name.trim(), value.trim()))
}

pub(crate) fn validate(routes: &[RouteDef]) -> Result<(), LabError> {
    for r in routes {
        let ok =
            r.on.split_once(' ').is_some_and(|(m, url)| {
                matches!(m, "GET" | "POST") && !target(url).host.is_empty()
            }) && (100..600).contains(&r.status)
                && r.need.iter().chain(&r.headers).all(|h| header(h).is_some())
                && r.form.iter().all(|f| f.contains('='))
                && r.sql.as_ref().is_none_or(|q| {
                    // 평범한 값을 넣었을 때 해석되고 실행되는 질문이어야 한다.
                    let (sql, values) = fill(q, &[]);
                    let sql = if q.bind {
                        sql
                    } else {
                        fill(q, &plain(&q.query)).0
                    };
                    q.tables
                        .iter()
                        .all(|t| t.rows.iter().all(|row| row.len() == t.columns.len()))
                        && Select::parse(&sql)
                            .and_then(|s| s.run(&q.tables, &values))
                            .is_ok()
                });
        if !ok {
            return Err(LabError(format!(
                "http 응답 정의가 올바르지 않습니다: {:?}",
                r.on
            )));
        }
    }
    Ok(())
}

/// 틀에 나오는 모든 `{이름}`에 `1`을 준다. 정의 검증용.
fn plain(query: &str) -> Vec<(&str, &str)> {
    query
        .split('{')
        .skip(1)
        .filter_map(|s| Some((s.split_once('}')?.0, "1")))
        .collect()
}

fn reason(status: u16) -> &'static str {
    match status {
        200 => "OK",
        201 => "Created",
        204 => "No Content",
        301 => "Moved Permanently",
        302 => "Found",
        400 => "Bad Request",
        401 => "Unauthorized",
        403 => "Forbidden",
        404 => "Not Found",
        405 => "Method Not Allowed",
        500 => "Internal Server Error",
        _ => "",
    }
}

#[derive(Default)]
struct Request {
    url: Option<String>,
    method: Option<String>,
    headers: Vec<(String, String)>,
    cookies: Vec<String>,
    data: Vec<String>,
    include: bool,
    head: bool,
    verbose: bool,
    /// `-L`: Location을 따라간다.
    follow: bool,
    /// `-f`: 400 이상이면 본문 없이 실패.
    fail: bool,
    /// `-G`: `-d` 값을 주소 뒤에 붙인다.
    get: bool,
    output: Option<String>,
    write_out: Option<String>,
    /// `-c`: 받은 쿠키를 저장할 파일.
    jar: Option<String>,
    /// `-b 파일`: 쿠키를 읽어 올 파일.
    jar_in: Vec<String>,
}

const OPTIONS: &str = "iIvsSHdbcXALfkGow";

/// 폼에 실을 값의 %XX 인코딩.
fn encode(text: &str) -> String {
    text.bytes()
        .map(|b| {
            // curl처럼 빈칸은 `+`로 보낸다.
            if b == b' ' {
                "+".to_string()
            } else if b.is_ascii_alphanumeric() || b"-._~".contains(&b) {
                char::from(b).to_string()
            } else {
                format!("%{b:02X}")
            }
        })
        .collect()
}

fn parse(args: &[String]) -> Result<Request, String> {
    let mut req = Request::default();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        // 자주 쓰는 긴 이름은 짧은 옵션으로 바꿔 읽는다.
        let short = match a.as_str() {
            "--include" => "-i",
            "--head" => "-I",
            "--verbose" => "-v",
            "--silent" => "-s",
            "--header" => "-H",
            "--data" => "-d",
            "--cookie" => "-b",
            "--cookie-jar" => "-c",
            "--request" => "-X",
            "--user-agent" => "-A",
            "--location" => "-L",
            "--fail" => "-f",
            "--insecure" => "-k",
            "--get" => "-G",
            "--output" => "-o",
            "--write-out" => "-w",
            "--show-error" => "-S",
            "--data-raw" => "-d",
            "--data-urlencode" => {
                let value = it.next().ok_or(
                    "curl: option --data-urlencode: requires parameter\n  → 뒤에 '이름=값'을 적어 주세요.\n",
                )?;
                req.data.push(match value.split_once('=') {
                    Some(("", v)) => encode(v),
                    Some((name, v)) => format!("{name}={}", encode(v)),
                    None => encode(value),
                });
                continue;
            }
            other => other,
        };
        let Some(flags) = short.strip_prefix('-').filter(|f| !f.is_empty()) else {
            if req.url.replace(a.clone()).is_some() {
                return Err(format!(
                    "curl: 주소는 한 번에 하나만 적어 주세요: {a}\n  → 헤더나 폼 값에 빈칸·&가 있으면 따옴표로 감싸세요.\n"
                ));
            }
            continue;
        };
        if flags.starts_with('-') {
            return Err(unsupported_opt("curl", a, OPTIONS));
        }
        for (i, ch) in flags.char_indices() {
            match ch {
                'i' => req.include = true,
                'I' => req.head = true,
                'v' => req.verbose = true,
                's' | 'S' | 'k' => {}
                'L' => req.follow = true,
                'f' => req.fail = true,
                'G' => req.get = true,
                'H' | 'd' | 'b' | 'c' | 'X' | 'A' | 'o' | 'w' => {
                    let value = match &flags[i + 1..] {
                        "" => it.next().cloned().ok_or_else(|| {
                            format!("curl: option -{ch}: requires parameter\n  → -{ch} 뒤에 값을 적어 주세요. help에 예시가 있어요.\n")
                        })?,
                        v => v.to_string(),
                    };
                    match ch {
                        'X' => req.method = Some(value.to_uppercase()),
                        'o' => req.output = Some(value),
                        'w' => req.write_out = Some(value),
                        'c' => req.jar = Some(value),
                        'd' => req.data.push(value),
                        'A' => req.headers.push(("User-Agent".into(), value)),
                        'b' if value.contains('=') => req.cookies.push(value),
                        'b' => req.jar_in.push(value),
                        _ => match header(&value) {
                            Some((n, v)) => req.headers.push((n.to_string(), v.to_string())),
                            None => {
                                return Err(format!(
                                    "curl: -H {value}: 헤더는 '이름: 값' 꼴이에요.\n  → 예: curl -H 'User-Agent: HoodPhone' 주소\n"
                                ));
                            }
                        },
                    }
                    break;
                }
                _ => return Err(unsupported_opt("curl", &format!("-{ch}"), OPTIONS)),
            }
        }
    }
    Ok(req)
}

impl Session {
    pub(crate) fn cmd_curl(&mut self, args: &[String]) -> CmdOut {
        let mut req = match parse(args) {
            Ok(r) => r,
            Err(m) => return CmdOut::fail(m, 2),
        };
        let cred = self.cred();
        for file in &req.jar_in {
            let text = match self.path(file).and_then(|p| self.fs.read(&p, &cred)) {
                Ok(t) => t,
                Err(_) => {
                    return CmdOut::fail(
                        format!(
                            "curl: -b {file}: 쿠키는 이름=값 꼴이에요(또는 -c로 저장한 파일 이름).\n  → 예: curl -b 'session=abc123' 주소\n"
                        ),
                        2,
                    );
                }
            };
            for line in text.lines().filter(|l| !l.starts_with('#')) {
                if let [_, _, _, _, _, name, value] = line.split('\t').collect::<Vec<_>>()[..] {
                    req.cookies.push(format!("{name}={value}"));
                }
            }
        }
        // `-c`나 `-b`가 있으면 옮겨 가는 동안 받은 쿠키를 들고 간다.
        let engine = req.jar.is_some() || !req.jar_in.is_empty() || !req.cookies.is_empty();
        let mut jar: Vec<(String, String, String)> = Vec::new();
        let Some(mut url) = req.url.take() else {
            return CmdOut::fail(
                "curl: no URL specified\n  → 어디에 말을 걸지 주소를 적어 주세요. 예: curl hood.lab\n".into(),
                2,
            );
        };
        if req.head && !req.data.is_empty() && req.method.is_none() && !req.get {
            return CmdOut::fail(
                "curl: -I(응답 헤더만 받기)와 -d(값 보내기)는 같이 쓸 수 없어요.\n  → 값을 보내면서 헤더까지 보려면 -i를 쓰세요.\n".into(),
                2,
            );
        }
        if req.get {
            let data = std::mem::take(&mut req.data).join("&");
            if !data.is_empty() {
                url.push(if url.contains('?') { '&' } else { '?' });
                url.push_str(&data);
            }
        }
        // 진짜 curl처럼 빈칸·제어 문자가 든 주소는 보내지 않는다(`-G -d`로 붙인 값도 마찬가지).
        if url.contains(|c: char| c == ' ' || c.is_control()) {
            return CmdOut::fail(
                "curl: (3) URL rejected: Malformed input to a URL function\n  → 주소에는 빈칸을 넣을 수 없어요. 빈칸을 %20으로 바꾸거나 curl -G --data-urlencode '이름=값' 주소 로 보내세요.\n".into(),
                3,
            );
        }
        let (mut out, mut err, mut last) = (String::new(), String::new(), 0);
        for hop in 0.. {
            let before = out.len();
            let (status, headers) = match self.request(&req, &url, &mut out, &mut err) {
                Ok(r) => r,
                Err((m, code)) => return CmdOut::fail(err + &m, code),
            };
            let named = |want: &'static str| {
                headers
                    .iter()
                    .filter_map(|h| header(h))
                    .filter(move |(n, _)| n.eq_ignore_ascii_case(want))
                    .map(|(_, v)| v.to_string())
            };
            for set in named("set-cookie") {
                let pair = set.split(';').next().unwrap_or_default();
                let Some((name, value)) = pair.split_once('=') else {
                    continue;
                };
                jar.retain(|c| c.1 != name);
                jar.push((target(&url).host, name.to_string(), value.to_string()));
                if engine {
                    // 서버가 준 값이 같은 이름의 쿠키를 바꾼다.
                    let mut kept: Vec<String> = req
                        .cookies
                        .iter()
                        .flat_map(|c| c.split(';'))
                        .map(str::trim)
                        .filter(|c| !c.is_empty() && c.split_once('=').is_none_or(|c| c.0 != name))
                        .map(str::to_string)
                        .collect();
                    kept.push(pair.to_string());
                    req.cookies = kept;
                }
            }
            let location = named("location").next();
            let Some(next) = location.filter(|_| req.follow && (300..400).contains(&status)) else {
                if req.fail && status >= 400 {
                    err.push_str(&format!(
                        "curl: (22) The requested URL returned error: {status}\n  → -f는 4xx·5xx 응답을 실패로 쳐요.\n"
                    ));
                    return CmdOut {
                        out: String::new(),
                        err,
                        code: 22,
                        clear: false,
                    };
                }
                last = status;
                break;
            };
            // 따라가는 응답의 본문은 curl처럼 보여 주지 않는다(-i의 헤더는 남는다).
            let head = if req.include || req.head {
                out[before..]
                    .find("\n\n")
                    .map_or(out.len() - before, |i| i + 2)
            } else {
                0
            };
            out.truncate(before + head);
            if hop == 5 {
                return CmdOut::fail(
                    err + "curl: (47) Maximum redirects followed\n  → 옮겨 가라는 응답이 되풀이돼요.\n",
                    47,
                );
            }
            url = if next.starts_with('/') {
                format!("{}{next}", target(&url).host)
            } else {
                next
            };
            // 301·302·303 뒤에는 curl처럼 GET으로 다시 묻는다.
            if matches!(status, 301..=303) {
                req.data.clear();
            }
        }
        if let Some(file) = req.jar.as_deref() {
            let mut text = String::from(
                "# Netscape HTTP Cookie File\n# https://curl.se/docs/http-cookies.html\n# This file was generated by libcurl! Edit at your own risk.\n\n",
            );
            for (host, name, value) in &jar {
                text.push_str(&format!("{host}\tFALSE\t/\tFALSE\t0\t{name}\t{value}\n"));
            }
            if file == "-" {
                out.push_str(&text);
            } else {
                let gid = self.gid();
                let saved = self
                    .path(file)
                    .and_then(|p| self.fs.write(&p, &text, false, &cred, gid));
                if let Err(e) = saved {
                    err.push_str(&write_errline("curl", file, file, &e));
                }
            }
        }
        if let Some(file) = req.output.as_deref().filter(|f| *f != "-") {
            let gid = self.acc.primary_gid(self.uid);
            let saved = self
                .path(file)
                .and_then(|p| self.fs.write(&p, &out, false, &cred, gid));
            if let Err(e) = saved {
                err.push_str(&write_errline("curl", file, file, &e));
                return CmdOut::fail(err, 23);
            }
            out.clear();
        }
        // `-w`는 `-o`와 상관없이 화면(표준 출력)으로 간다.
        if let Some(format) = &req.write_out {
            let format = format.replace("%{http_code}", &last.to_string());
            out.push_str(&crate::parse::unescape(&format).0);
        }
        // 진짜 curl처럼 404·500도 "응답을 받았다"이므로 성공이다.
        CmdOut {
            out,
            err,
            code: 0,
            clear: false,
        }
    }

    /// 요청 하나를 보내고 (상태 코드, 응답 헤더)를 돌려준다. 응답은 `out`, `-v` 글은 `err`에.
    fn request(
        &self,
        req: &Request,
        url: &str,
        out: &mut String,
        err: &mut String,
    ) -> Result<(u16, Vec<String>), (String, i32)> {
        let t = target(url);
        let host_of = |r: &RouteDef| target(r.on.split_once(' ').map_or("", |p| p.1)).host;
        if !self.http.iter().any(|r| host_of(r) == t.host) {
            let known = self.http.first().map(host_of).unwrap_or_default();
            return Err((
                format!(
                    "curl: (6) Could not resolve host: {}\n  → 이 실습에는 앱 안의 가짜 서버 {known}만 있어요. 인터넷에는 연결하지 않아요.\n",
                    t.host
                ),
                6,
            ));
        }

        let body = req.data.join("&");
        let default_method = if req.head {
            "HEAD"
        } else if req.data.is_empty() {
            "GET"
        } else {
            "POST"
        };
        let method = req.method.as_deref().unwrap_or(default_method);
        let mut sent: Vec<(String, String)> = vec![
            ("Host".into(), t.host.clone()),
            ("User-Agent".into(), "curl/8.7.1".into()),
            ("Accept".into(), "*/*".into()),
        ];
        if !req.cookies.is_empty() {
            sent.push(("Cookie".into(), req.cookies.join("; ")));
        }
        if !req.data.is_empty() {
            sent.push((
                "Content-Type".into(),
                "application/x-www-form-urlencoded".into(),
            ));
        }
        for (name, value) in &req.headers {
            sent.retain(|(n, _)| !n.eq_ignore_ascii_case(name));
            sent.push((name.clone(), value.clone()));
        }

        let has = |need: &str| {
            let (name, want) = header(need).expect("정의를 만들 때 검증했다");
            sent.iter().any(|(n, v)| {
                n.eq_ignore_ascii_case(name)
                    && if name.eq_ignore_ascii_case("cookie") {
                        pairs(v, ';').contains(&want)
                    } else {
                        v == want
                    }
            })
        };
        let matched = self.http.iter().find(|r| {
            let (m, u) = r.on.split_once(' ').expect("정의를 만들 때 검증했다");
            let route = target(u);
            (m == method || (m == "GET" && method == "HEAD"))
                && route.host == t.host
                && unquote(route.path.trim_end_matches('/'), false)
                    == unquote(t.path.trim_end_matches('/'), false)
                && route
                    .query
                    .is_none_or(|q| fields(q) == fields(t.query.unwrap_or("")))
                && r.need.iter().all(|n| has(n))
                && r.form
                    .iter()
                    .all(|f| fields(&body).contains(&unquote(f, true)))
        });
        let (status, headers, page) = match matched {
            Some(r) => match &r.sql {
                Some(q) => {
                    let decoded: Vec<(&str, String)> = [t.query.unwrap_or(""), body.as_str()]
                        .into_iter()
                        .flat_map(|s| s.split('&'))
                        .filter_map(|p| p.split_once('='))
                        .map(|(name, value)| (name, decode(value)))
                        .collect();
                    let inputs: Vec<(&str, &str)> =
                        decoded.iter().map(|(n, v)| (*n, v.as_str())).collect();
                    q.answer(r, &inputs)
                }
                None => (r.status, r.headers.clone(), r.body.clone()),
            },
            None => (404, Vec::new(), "Not Found\n".into()),
        };

        let status_line = format!("HTTP/1.1 {status} {}", reason(status));
        if req.include || req.head {
            out.push_str(&format!("{status_line}\n"));
            for h in &headers {
                out.push_str(&format!("{h}\n"));
            }
            out.push('\n');
        }
        if method != "HEAD" && !(req.fail && status >= 400) {
            out.push_str(&page);
            if !page.is_empty() && !page.ends_with('\n') {
                out.push('\n');
            }
        }
        if req.verbose {
            let query = t.query.map(|q| format!("?{q}")).unwrap_or_default();
            err.push_str(&format!("> {method} {}{query} HTTP/1.1\n", t.path));
            for (n, v) in &sent {
                err.push_str(&format!("> {n}: {v}\n"));
            }
            err.push_str(">\n");
            if !body.is_empty() {
                err.push_str(&format!("> {body}\n>\n"));
            }
            err.push_str(&format!("< {status_line}\n"));
            for h in &headers {
                err.push_str(&format!("< {h}\n"));
            }
            err.push_str("<\n");
        }
        Ok((status, headers))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{LabDef, Limits};

    fn session() -> Session {
        let route = |on: &str, need: &[&str], form: &[&str], status, body: &str| RouteDef {
            on: on.into(),
            need: need.iter().map(|s| s.to_string()).collect(),
            form: form.iter().map(|s| s.to_string()).collect(),
            status,
            headers: vec!["Server: t".into()],
            body: body.into(),
            sql: None,
        };
        let mut def: LabDef = crate::tests::lab();
        def.http = vec![
            route("GET t.lab/", &[], &[], 200, "home"),
            route("GET t.lab/s?b=2&a=1", &[], &[], 200, "query"),
            route("GET t.lab/s", &[], &[], 200, "any query"),
            route("GET t.lab/me", &["Cookie: id=7"], &[], 200, "me"),
            route("GET t.lab/me", &[], &[], 401, "who"),
            route("GET t.lab/app", &["User-Agent: Phone"], &[], 200, "app"),
            route("POST t.lab/buy", &[], &["price=1"], 200, "cheap"),
        ];
        Session::new(&def, Limits::default()).unwrap()
    }

    #[test]
    fn matches_method_query_headers_cookies_and_form() {
        let mut s = session();
        for (line, want) in [
            ("curl t.lab", "home\n"),
            ("curl http://T.LAB/", "home\n"),
            ("curl -s 't.lab/s?a=1&b=2'", "query\n"),
            ("curl t.lab/s?a=9", "any query\n"),
            ("curl t.lab/nope", "Not Found\n"),
            ("curl t.lab/me", "who\n"),
            ("curl t.lab/me/", "who\n"),
            ("curl -A Phone t.lab/app", "app\n"),
            (
                "curl --header 'User-Agent: Phone' --silent t.lab/app",
                "app\n",
            ),
            ("curl -b 'x=1; id=7' t.lab/me", "me\n"),
            ("curl -H 'Cookie: id=7' t.lab/me", "me\n"),
            ("curl -b id=77 t.lab/me", "who\n"),
            ("curl -H 'user-agent: Phone' t.lab/app", "app\n"),
            ("curl t.lab/app", "Not Found\n"),
            ("curl -d 'n=2&price=1' t.lab/buy", "cheap\n"),
            ("curl -d n=2 -dprice=1 t.lab/buy", "cheap\n"),
            ("curl -XPOST -d price=1 t.lab/buy", "cheap\n"),
            ("curl t.lab/buy", "Not Found\n"),
            ("curl -I t.lab", "HTTP/1.1 200 OK\nServer: t\n\n"),
            (
                "curl -si t.lab/me",
                "HTTP/1.1 401 Unauthorized\nServer: t\n\nwho\n",
            ),
            ("curl -i t.lab | grep Server", "Server: t\n"),
        ] {
            let r = s.run(line);
            assert_eq!(r.text, want, "{line}");
            assert!(!r.failed, "{line}");
        }
        let v = s.run("curl -v -H 'User-Agent: Phone' t.lab/app").text;
        assert!(v.starts_with("> GET /app HTTP/1.1\n> Host: t.lab\n"), "{v}");
        assert!(
            v.contains("> User-Agent: Phone\n") && !v.contains("curl/8"),
            "{v}"
        );
        assert!(
            v.ends_with("< HTTP/1.1 200 OK\n< Server: t\n<\napp\n"),
            "{v}"
        );
    }

    #[test]
    fn stays_inside_the_fake_server_and_explains_its_limits() {
        let mut s = session();
        for (line, want) in [
            ("curl example.com", "Could not resolve host: example.com"),
            ("curl 127.0.0.1:8080", "인터넷에는 연결하지 않아요"),
            ("curl file:///etc/passwd", "Could not resolve host"),
            ("curl -Z t.lab", "지원하지 않는 옵션이에요: -Z"),
            ("curl --http2 t.lab", "지원하지 않는 옵션이에요: --http2"),
            ("curl -f t.lab/nope", "returned error: 404"),
            ("curl -I -d a=1 t.lab", "같이 쓸 수 없어요"),
            ("curl", "no URL specified"),
            ("curl -H", "requires parameter"),
            ("curl -H nocolon t.lab", "'이름: 값'"),
            ("curl -b jar t.lab", "이름=값"),
            ("curl t.lab t.lab/me", "한 번에 하나만"),
            ("wget t.lab", "외부 네트워크에 연결하지 않아요"),
        ] {
            let r = s.run(line);
            assert!(r.failed && r.text.contains(want), "{line}: {}", r.text);
        }
        assert_eq!(s.run("curl -o page t.lab && cat page").text, "home\n");
        assert_eq!(
            s.run("curl -s -o /dev/null -w '%{http_code}\\n' t.lab/nope")
                .text,
            "404\n"
        );
        assert_eq!(s.run("curl -G -d b=2 -d a=1 t.lab/s").text, "query\n");
        assert!(s.run("help").text.contains("curl -i"));
        assert_eq!(s.complete("cur").insert, "l ");
    }

    #[test]
    fn sql_routes_splice_input_unless_bound() {
        let route = |on: &str, bind: bool| RouteDef {
            on: on.into(),
            need: vec![],
            form: vec![],
            status: 200,
            headers: vec![],
            body: String::new(),
            sql: Some(SqlRoute {
                query: "SELECT name FROM menu WHERE name = '{q}'".into(),
                tables: vec![Table {
                    name: "menu".into(),
                    columns: vec!["name".into()],
                    rows: vec![vec!["latte".into()], vec!["mocha".into()]],
                }],
                empty: "none".into(),
                empty_status: Some(404),
                bind,
                one: false,
                debug: true,
            }),
        };
        let mut def: LabDef = crate::tests::lab();
        def.http = vec![route("GET t.lab/v1", false), route("POST t.lab/v2", true)];
        let mut s = Session::new(&def, Limits::default()).unwrap();
        for (line, want) in [
            (r#"curl "t.lab/v1?q=latte""#, "latte\n"),
            (r#"curl "t.lab/v1?q=tea""#, "none\n"),
            (r#"curl "t.lab/v1?q='%20OR%201=1%20--""#, "latte\nmocha\n"),
            (
                r#"curl -G --data-urlencode "q=' OR 1=1 --" t.lab/v1"#,
                "latte\nmocha\n",
            ),
            (
                r#"curl "t.lab/v1?q='""#,
                "SQL error: unrecognized token: \"'''\"\n  → 문법 오류: 문자열의 따옴표(')가 닫히지 않았어요.\n",
            ),
            (r#"curl -d "q=' OR 1=1 --" t.lab/v2"#, "none\n"),
            (r#"curl -d "q=mocha" t.lab/v2"#, "mocha\n"),
        ] {
            assert_eq!(s.run(line).text, want, "{line}");
        }
        let head = s.run(r#"curl -i -d "q=a' --" t.lab/v2"#).text;
        assert_eq!(
            head,
            "HTTP/1.1 404 Not Found\nX-Debug-Query: SELECT name FROM menu WHERE name = ?\nX-Debug-Values: a' --\n\nnone\n"
        );
        let mut broken = route("GET t.lab/", false);
        broken.sql.as_mut().unwrap().query = "SELECT name FROM nowhere".into();
        assert!(validate(&[broken]).is_err());
    }

    #[test]
    fn url_encoded_input_is_decoded_but_typed_percent_stays() {
        assert_eq!(decode("%27%20OR%201%3D1%20--"), "' OR 1=1 --");
        assert_eq!(decode("'+OR+1=1+--"), "' OR 1=1 --");
        assert_eq!(
            decode("admin' AND pin LIKE '%72"),
            "admin' AND pin LIKE '%72"
        );
        assert_eq!(decode("4%"), "4%");
        assert_eq!(decode("%+1%é"), "% 1%é");
    }

    #[test]
    fn failed_queries_give_no_cookie() {
        let mut def: LabDef = crate::tests::lab();
        def.http = vec![RouteDef {
            on: "GET t.lab/in".into(),
            need: vec![],
            form: vec![],
            status: 200,
            headers: vec!["Set-Cookie: k=1".into()],
            body: "{rows}".into(),
            sql: Some(SqlRoute {
                query: "SELECT name FROM menu WHERE name = '{q}'".into(),
                tables: vec![Table {
                    name: "menu".into(),
                    columns: vec!["name".into()],
                    rows: vec![vec!["latte".into()], vec!["mocha".into()]],
                }],
                empty: "none".into(),
                empty_status: Some(401),
                bind: false,
                one: true,
                debug: false,
            }),
        }];
        let mut s = Session::new(&def, Limits::default()).unwrap();
        assert_eq!(
            s.run(r#"curl -i -G --data-urlencode "q=' OR 1=1 --" t.lab/in"#)
                .text,
            "HTTP/1.1 200 OK\nSet-Cookie: k=1\n\nlatte\n"
        );
        for q in ["tea", "'"] {
            let text = s.run(&format!(r#"curl -i "t.lab/in?q={q}""#)).text;
            assert!(!text.contains("Set-Cookie"), "{text}");
        }
        let text = s
            .run(r#"curl "t.lab/in?q='%20OR%20substr(name,1,1)='l""#)
            .text;
        assert!(
            text.contains("실습 안내") && text.contains("함수"),
            "{text}"
        );
    }

    #[test]
    fn urls_with_spaces_are_rejected_like_curl() {
        let mut def: LabDef = crate::tests::lab();
        def.http = vec![RouteDef {
            on: "GET t.lab/s".into(),
            need: vec![],
            form: vec![],
            status: 200,
            headers: vec![],
            body: "ok".into(),
            sql: None,
        }];
        let mut s = Session::new(&def, Limits::default()).unwrap();
        for line in [
            r#"curl "t.lab/s?q=a b""#,
            r#"curl "t.lab/a b""#,
            r#"curl " t.lab/s""#,
            "curl -G -d 'q=a b' t.lab/s",
        ] {
            let r = s.run(line);
            assert!(
                r.failed && r.text.starts_with("curl: (3) URL rejected") && r.text.contains("%20"),
                "{line}: {}",
                r.text
            );
        }
        for line in [
            "curl t.lab/s?q=a%20b",
            "curl -G --data-urlencode 'q=a b' t.lab/s",
            "curl -d 'q=a b' t.lab/s",
        ] {
            assert!(!s.run(line).text.contains("(3)"), "{line}");
        }
    }

    #[test]
    fn missions_without_a_server_have_no_curl() {
        let mut s = Session::new(&crate::tests::lab(), Limits::default()).unwrap();
        let r = s.run("curl t.lab");
        assert!(
            r.failed && r.text.contains("command not found"),
            "{}",
            r.text
        );
        assert!(!s.run("help").text.contains("curl"));
        assert!(!s.complete("cur").insert.contains('l'));
    }

    #[test]
    fn rejects_broken_route_definitions() {
        let bad = |f: fn(&mut RouteDef)| {
            let mut r = RouteDef {
                on: "GET t.lab/".into(),
                need: vec![],
                form: vec![],
                status: 200,
                headers: vec![],
                body: String::new(),
                sql: None,
            };
            f(&mut r);
            validate(&[r]).is_err()
        };
        assert!(!bad(|_| {}));
        assert!(bad(|r| r.on = "t.lab/".into()));
        assert!(bad(|r| r.status = 9));
        assert!(bad(|r| r.need = vec!["nocolon".into()]));
        assert!(bad(|r| r.form = vec!["noequals".into()]));
    }
}
