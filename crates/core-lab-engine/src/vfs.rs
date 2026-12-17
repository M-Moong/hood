//! 세션별 메모리 가상 파일시스템. 호스트 파일에 접근하지 않는다.
//! 사용자가 적은 경로의 `..`는 글자 그대로 한 단계 위로 처리한다(bash의 논리 경로).
use crate::Limits;
use std::collections::{BTreeMap, VecDeque};

pub const R: u16 = 4;
pub const W: u16 = 2;
pub const X: u16 = 1;

/// 사용자 한 명의 권한 정보.
#[derive(Debug, Clone)]
pub struct Cred {
    pub uid: u32,
    /// 기본 그룹 + 보조 그룹.
    pub gids: Vec<u32>,
}

impl Cred {
    pub fn root() -> Self {
        Self {
            uid: 0,
            gids: vec![0],
        }
    }

    /// `bit`(R/W/X)를 허용하는가. root는 모두 허용한다.
    pub fn allows(&self, node: &Node, bit: u16) -> bool {
        if self.uid == 0 {
            return true;
        }
        let shift = if self.uid == node.uid {
            6
        } else if self.gids.contains(&node.gid) {
            3
        } else {
            0
        };
        (node.mode >> shift) & bit != 0
    }
}

#[derive(Debug, Clone)]
pub struct Node {
    pub mode: u16,
    pub uid: u32,
    pub gid: u32,
    /// 바뀐 순서(`ls -t`). 처음부터 있던 것은 0.
    pub mtime: u64,
    pub data: Data,
}

#[derive(Debug, Clone)]
pub enum Data {
    File(String),
    Dir(BTreeMap<String, Node>),
    /// 심볼릭 링크. 값은 적힌 그대로의 대상 경로.
    Link(String),
}

impl Node {
    pub fn dir(mode: u16, uid: u32, gid: u32) -> Self {
        Self {
            mode,
            uid,
            gid,
            mtime: 0,
            data: Data::Dir(BTreeMap::new()),
        }
    }

    pub fn file(text: &str, mode: u16, uid: u32, gid: u32) -> Self {
        Self {
            mode,
            uid,
            gid,
            mtime: 0,
            data: Data::File(text.to_string()),
        }
    }

    pub fn is_dir(&self) -> bool {
        matches!(self.data, Data::Dir(_))
    }

    pub fn is_file(&self) -> bool {
        matches!(self.data, Data::File(_))
    }

    /// 파일 내용 바이트, 폴더는 4096.
    pub fn size(&self) -> usize {
        match &self.data {
            Data::File(t) | Data::Link(t) => t.len(),
            Data::Dir(_) => 4096,
        }
    }

    fn any_file(&self, pred: &dyn Fn(&str) -> bool) -> bool {
        match &self.data {
            Data::File(t) => pred(t),
            Data::Dir(c) => c.values().any(|n| n.any_file(pred)),
            Data::Link(_) => false,
        }
    }

    /// (노드 수, 파일 내용 바이트)
    fn usage(&self) -> (usize, usize) {
        match &self.data {
            Data::File(t) | Data::Link(t) => (1, t.len()),
            Data::Dir(c) => c.values().fold((1, 0), |(n, b), c| {
                let (cn, cb) = c.usage();
                (n + cn, b + cb)
            }),
        }
    }
}

/// 오류 종류. `en`은 실제 Linux가 보여 주는 문구, `ko`는 초보자용 안내.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Errno {
    NoEnt,
    Acces,
    IsDir,
    NotDir,
    Exist,
    NotEmpty,
    NoSpace,
    NameTooLong,
    TooDeep,
    Loop,
    Other(&'static str, &'static str),
}

impl Errno {
    pub fn en(&self) -> &'static str {
        match self {
            Self::NoEnt => "No such file or directory",
            Self::Acces => "Permission denied",
            Self::IsDir => "Is a directory",
            Self::NotDir => "Not a directory",
            Self::Exist => "File exists",
            Self::NotEmpty => "Directory not empty",
            Self::NoSpace => "No space left on device",
            Self::NameTooLong => "File name too long",
            Self::TooDeep => "Path too deep",
            Self::Loop => "Too many levels of symbolic links",
            Self::Other(en, _) => en,
        }
    }

    pub fn ko(&self) -> &'static str {
        match self {
            Self::NoEnt => "그런 파일이나 폴더가 없어요. ls로 이름과 위치를 확인해 보세요.",
            Self::Acces => "권한이 없어요. ls -l로 파일의 권한을 확인해 보세요.",
            Self::IsDir => "파일이 아니라 폴더예요.",
            Self::NotDir => "폴더가 아니라 파일이에요.",
            Self::Exist => "같은 이름이 이미 있어요.",
            Self::NotEmpty => "안에 내용이 있는 폴더예요.",
            Self::NoSpace => "실습 디스크가 가득 찼어요. 파일을 지우거나 실습을 초기화하세요.",
            Self::NameTooLong => "이름이 너무 길어요(최대 255바이트).",
            Self::TooDeep => "폴더가 너무 깊어요.",
            Self::Loop => "링크가 서로를 가리켜 끝이 없어요. ls -l로 가리키는 곳을 확인해 보세요.",
            Self::Other(_, ko) => ko,
        }
    }
}

pub type Res<T> = Result<T, Errno>;
pub type Comps = Vec<String>;

/// `cwd` 기준으로 경로를 정리해 구성 요소 목록으로 만든다.
pub fn normalize(cwd: &[String], path: &str, max_depth: usize) -> Res<Comps> {
    if path.is_empty() {
        return Err(Errno::NoEnt);
    }
    let mut out: Comps = if path.starts_with('/') {
        Vec::new()
    } else {
        cwd.to_vec()
    };
    for part in path.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                out.pop();
            }
            name => {
                check_name(name)?;
                out.push(name.to_string());
            }
        }
    }
    if out.len() > max_depth {
        return Err(Errno::TooDeep);
    }
    Ok(out)
}

fn check_name(name: &str) -> Res<()> {
    if name.len() > 255 {
        Err(Errno::NameTooLong)
    } else {
        Ok(())
    }
}

pub fn display(p: &[String]) -> String {
    format!("/{}", p.join("/"))
}

pub struct Vfs {
    root: Node,
    /// `/dev/null`. 트리에 심지 않아 `ls /`와 파일 수 한도는 그대로다.
    null: Node,
    clock: u64,
    limits: Limits,
}

fn is_null(p: &[String]) -> bool {
    p == ["dev", "null"]
}

impl Vfs {
    pub fn new(limits: Limits) -> Self {
        Self {
            root: Node::dir(0o755, 0, 0),
            null: Node::file("", 0o666, 0, 0),
            clock: 0,
            limits,
        }
    }

    /// 어느 파일이든 `pred`를 만족하는가(채점용, 권한 검사 없음).
    pub fn any_file(&self, pred: impl Fn(&str) -> bool) -> bool {
        self.root.any_file(&pred)
    }

    /// 권한 검사 없이 노드를 심는다(실습 정의 로딩 전용). 없는 상위 폴더는 root 소유로 만든다.
    pub fn seed(&mut self, p: &[String], node: Node) -> Res<()> {
        let (name, parents) = p.split_last().ok_or(Errno::Exist)?;
        let mut cur = &mut self.root;
        for part in parents {
            let Data::Dir(ch) = &mut cur.data else {
                return Err(Errno::NotDir);
            };
            cur = ch
                .entry(part.clone())
                .or_insert_with(|| Node::dir(0o755, 0, 0));
        }
        let Data::Dir(ch) = &mut cur.data else {
            return Err(Errno::NotDir);
        };
        match ch.get_mut(name) {
            // 이미 자동으로 만들어진 폴더의 소유자·권한만 갱신한다.
            Some(old) if old.is_dir() && node.is_dir() => {
                (old.mode, old.uid, old.gid) = (node.mode, node.uid, node.gid);
            }
            Some(_) => return Err(Errno::Exist),
            None => {
                ch.insert(name.clone(), node);
            }
        }
        self.check_total()
    }

    fn check_total(&self) -> Res<()> {
        let (n, b) = self.root.usage();
        if n > self.limits.max_nodes || b > self.limits.max_bytes {
            Err(Errno::NoSpace)
        } else {
            Ok(())
        }
    }

    /// 추가될 노드·바이트가 한도 안에 들어가는지 미리 본다. `freed`는 대체되어 사라질 바이트.
    fn room(&self, add_nodes: usize, add_bytes: usize, freed: usize) -> Res<()> {
        let (n, b) = self.root.usage();
        if n + add_nodes > self.limits.max_nodes
            || (b + add_bytes).saturating_sub(freed) > self.limits.max_bytes
        {
            Err(Errno::NoSpace)
        } else {
            Ok(())
        }
    }

    /// 링크를 풀어 실제 위치를 돌려준다. `last`면 마지막 이름이 링크여도 따라간다.
    pub fn resolve(&self, p: &[String], last: bool, c: &Cred) -> Res<Comps> {
        let mut todo: VecDeque<String> = p.iter().cloned().collect();
        let (mut done, mut hops) = (Comps::new(), 0);
        while let Some(name) = todo.pop_front() {
            // 링크 대상 안의 `..`
            if name == ".." {
                done.pop();
                continue;
            }
            done.push(name);
            let node = match self.raw(&done, c) {
                Ok(n) => n,
                Err(Errno::NoEnt) => {
                    done.extend(todo);
                    break;
                }
                Err(e) => return Err(e),
            };
            if let Data::Link(to) = &node.data
                && (last || !todo.is_empty())
            {
                hops += 1;
                if hops > MAX_LINK_HOPS || todo.len() > 4096 {
                    return Err(Errno::Loop);
                }
                done.pop();
                if to.starts_with('/') {
                    done.clear();
                }
                for part in to.rsplit('/').filter(|s| !s.is_empty() && *s != ".") {
                    todo.push_front(part.to_string());
                }
            }
        }
        Ok(done)
    }

    /// 경로의 노드(링크는 따라간다). 지나는 모든 폴더에 실행(x) 권한이 있어야 한다.
    pub fn get(&self, p: &[String], c: &Cred) -> Res<&Node> {
        self.raw(&self.resolve(p, true, c)?, c)
    }

    /// 마지막 이름이 링크면 링크 자체.
    pub fn lget(&self, p: &[String], c: &Cred) -> Res<&Node> {
        self.raw(&self.resolve(p, false, c)?, c)
    }

    /// 링크를 하나도 따라가지 않는다. 채점은 이것으로 본다(링크로 목표를 흉내 내지 못하게).
    pub fn raw(&self, p: &[String], c: &Cred) -> Res<&Node> {
        if is_null(p) {
            return Ok(&self.null);
        }
        let mut cur = &self.root;
        for name in p {
            let Data::Dir(ch) = &cur.data else {
                return Err(Errno::NotDir);
            };
            if !c.allows(cur, X) {
                return Err(Errno::Acces);
            }
            cur = ch.get(name).ok_or(Errno::NoEnt)?;
        }
        Ok(cur)
    }

    fn get_mut(&mut self, p: &[String], c: &Cred) -> Res<&mut Node> {
        let p = self.resolve(p, true, c)?;
        let mut cur = &mut self.root;
        for name in &p {
            if !cur.is_dir() {
                return Err(Errno::NotDir);
            }
            if !c.allows(cur, X) {
                return Err(Errno::Acces);
            }
            let Data::Dir(ch) = &mut cur.data else {
                return Err(Errno::NotDir);
            };
            cur = ch.get_mut(name).ok_or(Errno::NoEnt)?;
        }
        Ok(cur)
    }

    fn tick(&mut self) -> u64 {
        self.clock += 1;
        self.clock
    }

    /// 수정 시각만 지금으로 바꾼다. 주인이거나 쓸 수 있어야 한다.
    pub fn touch(&mut self, p: &[String], c: &Cred) -> Res<()> {
        if is_null(p) {
            return Ok(());
        }
        let now = self.tick();
        let node = self.get_mut(p, c)?;
        if c.uid != node.uid && !c.allows(node, W) {
            return Err(Errno::Acces);
        }
        node.mtime = now;
        Ok(())
    }

    /// 새 항목을 넣을 수 있는 폴더(쓰기+실행 권한)의 자식 목록.
    fn children_mut(&mut self, dir: &[String], c: &Cred) -> Res<&mut BTreeMap<String, Node>> {
        let now = self.tick();
        let node = self.get_mut(dir, c)?;
        if !node.is_dir() {
            return Err(Errno::NotDir);
        }
        if !c.allows(node, W) || !c.allows(node, X) {
            return Err(Errno::Acces);
        }
        node.mtime = now;
        let Data::Dir(ch) = &mut node.data else {
            return Err(Errno::NotDir);
        };
        Ok(ch)
    }

    /// `p`에 쓸 수 있는가: 있으면 그 항목, 없으면 담길 폴더의 권한을 본다.
    pub fn writable(&self, p: &[String], c: &Cred) -> bool {
        let ok = |n: &Node| c.allows(n, W) && (!n.is_dir() || c.allows(n, X));
        match self.get(p, c) {
            Ok(n) => ok(n),
            Err(Errno::NoEnt) => p
                .split_last()
                .is_some_and(|(_, dir)| self.get(dir, c).is_ok_and(ok)),
            Err(_) => false,
        }
    }

    /// 폴더 내용. 읽기(r) 권한이 필요하다.
    pub fn list(&self, p: &[String], c: &Cred) -> Res<&BTreeMap<String, Node>> {
        let node = self.get(p, c)?;
        let Data::Dir(ch) = &node.data else {
            return Err(Errno::NotDir);
        };
        if !c.allows(node, R) {
            return Err(Errno::Acces);
        }
        Ok(ch)
    }

    pub fn read(&self, p: &[String], c: &Cred) -> Res<&str> {
        let node = self.get(p, c)?;
        let Data::File(text) = &node.data else {
            return Err(Errno::IsDir);
        };
        if !c.allows(node, R) {
            return Err(Errno::Acces);
        }
        Ok(text)
    }

    /// 새 파일을 만들거나(없을 때, 모드 644) 내용을 덮어쓰거나 이어 쓴다.
    pub fn write(&mut self, p: &[String], text: &str, append: bool, c: &Cred, gid: u32) -> Res<()> {
        let p = &self.resolve(p, true, c)?;
        let (name, dir) = p.split_last().ok_or(Errno::IsDir)?;
        if is_null(p) {
            return Ok(());
        }
        let now = self.tick();
        match self.get(p, c) {
            Ok(node) => {
                let Data::File(old) = &node.data else {
                    return Err(Errno::IsDir);
                };
                if !c.allows(node, W) {
                    return Err(Errno::Acces);
                }
                let (add, freed) = if append {
                    (text.len(), 0)
                } else {
                    (text.len(), old.len())
                };
                self.room(0, add, freed)?;
                let node = self.get_mut(p, c)?;
                // `>>`로 아무것도 안 쓰면 그대로다.
                if !append || !text.is_empty() {
                    node.mtime = now;
                }
                let Data::File(old) = &mut node.data else {
                    return Err(Errno::IsDir);
                };
                if !append {
                    old.clear();
                }
                old.push_str(text);
                Ok(())
            }
            Err(Errno::NoEnt) => {
                self.room(1, text.len(), 0)?;
                let mut file = Node::file(text, 0o644, c.uid, gid);
                file.mtime = now;
                self.children_mut(dir, c)?.insert(name.clone(), file);
                Ok(())
            }
            Err(e) => Err(e),
        }
    }

    pub fn mkdir(&mut self, p: &[String], c: &Cred, gid: u32) -> Res<()> {
        let p = &self.resolve(p, false, c)?;
        let (name, dir) = p.split_last().ok_or(Errno::Exist)?;
        if self.raw(p, c).is_ok() {
            return Err(Errno::Exist);
        }
        self.room(1, 0, 0)?;
        let mut new = Node::dir(0o755, c.uid, gid);
        new.mtime = self.tick();
        let ch = self.children_mut(dir, c)?;
        if ch.contains_key(name) {
            return Err(Errno::Exist);
        }
        ch.insert(name.clone(), new);
        Ok(())
    }

    /// `ln -s`. 대상이 있는지는 보지 않는다.
    pub fn symlink(&mut self, to: &str, p: &[String], c: &Cred, gid: u32) -> Res<()> {
        let p = &self.resolve(p, false, c)?;
        let (name, dir) = p.split_last().ok_or(Errno::Exist)?;
        if self.raw(p, c).is_ok() {
            return Err(Errno::Exist);
        }
        if to.is_empty() {
            return Err(Errno::NoEnt);
        }
        self.room(1, to.len(), 0)?;
        let link = Node {
            mode: 0o777,
            uid: c.uid,
            gid,
            mtime: self.tick(),
            data: Data::Link(to.to_string()),
        };
        self.children_mut(dir, c)?.insert(name.clone(), link);
        Ok(())
    }

    /// 파일, 링크 또는 폴더(내용째)를 지운다. 폴더 처리 정책은 호출하는 명령이 정한다.
    pub fn remove(&mut self, p: &[String], c: &Cred) -> Res<()> {
        let p = &self.resolve(p, false, c)?;
        let (name, dir) = p.split_last().ok_or(Errno::Acces)?;
        self.raw(p, c)?;
        self.children_mut(dir, c)?.remove(name);
        Ok(())
    }

    /// `from`을 `to`(최종 경로)로 옮긴다. 기존 파일은 덮어쓰고, 비어 있는 폴더만 폴더로 바꿔 끼운다.
    pub fn rename(&mut self, from: &[String], to: &[String], c: &Cred) -> Res<()> {
        let from = &self.resolve(from, false, c)?[..];
        let to = &self.resolve(to, false, c)?[..];
        let (to_name, to_dir) = to.split_last().ok_or(Errno::Exist)?;
        let (from_name, from_dir) = from.split_last().ok_or(Errno::Acces)?;
        if from == to {
            return Err(Errno::Other(
                "are the same file",
                "같은 파일이에요. 다른 이름이나 위치를 적어 주세요.",
            ));
        }
        if to.starts_with(from) {
            return Err(Errno::Other(
                "cannot move a directory into itself",
                "폴더를 자기 자신 안으로 옮길 수 없어요.",
            ));
        }
        let src_is_dir = self.raw(from, c)?.is_dir();
        match self.raw(to, c) {
            Ok(dst) => match (&dst.data, src_is_dir) {
                (Data::Dir(ch), true) if !ch.is_empty() => return Err(Errno::NotEmpty),
                (Data::Dir(_), false) => return Err(Errno::IsDir),
                (Data::File(_) | Data::Link(_), true) => return Err(Errno::NotDir),
                _ => {}
            },
            Err(Errno::NoEnt) => {}
            Err(e) => return Err(e),
        }
        // 두 폴더 모두 쓸 수 있는지 먼저 확인한 뒤 옮긴다(중간에 실패해도 원본이 남는다).
        self.children_mut(to_dir, c)?;
        let node = self
            .children_mut(from_dir, c)?
            .remove(from_name)
            .ok_or(Errno::NoEnt)?;
        if let Ok(ch) = self.children_mut(to_dir, c) {
            ch.insert(to_name.clone(), node);
        }
        Ok(())
    }

    /// `from`을 `to`(최종 경로)로 복사한다. 새 항목은 호출자 소유가 되고 쓰기 권한 일부(022)는 빠진다.
    /// 이미 있는 폴더에는 합친다. `keep`(`cp -p`, `-a`)은 권한과 수정 시각을 그대로 둔다.
    pub fn copy(
        &mut self,
        from: &[String],
        to: &[String],
        c: &Cred,
        gid: u32,
        keep: bool,
        follow: bool,
    ) -> Res<()> {
        let from = &self.resolve(from, follow, c)?[..];
        let to = &self.resolve(to, true, c)?[..];
        if from == to {
            return Err(Errno::Other(
                "are the same file",
                "같은 파일이에요. 다른 이름이나 위치를 적어 주세요.",
            ));
        }
        if to.starts_with(from) {
            return Err(Errno::Other(
                "cannot copy a directory into itself",
                "폴더를 자기 자신 안으로 복사할 수 없어요.",
            ));
        }
        let src = self.raw(from, c)?;
        check_readable(src, c)?;
        let mut copy = src.clone();
        if is_null(to) {
            return Ok(());
        }
        let (to_name, to_dir) = to.split_last().ok_or(Errno::Exist)?;
        let existing = match self.get(to, c) {
            Ok(dst) => Some((dst.is_dir(), dst.size(), c.allows(dst, W))),
            Err(Errno::NoEnt) => None,
            Err(e) => return Err(e),
        };
        let now = self.tick();
        match existing {
            Some((true, ..)) => {
                let Data::Dir(kids) = copy.data else {
                    return Err(Errno::IsDir);
                };
                return kids.keys().try_for_each(|k| {
                    let child = |p: &[String]| [p, std::slice::from_ref(k)].concat();
                    self.copy(&child(from), &child(to), c, gid, keep, false)
                });
            }
            Some((false, old_len, can_write)) => {
                if copy.is_dir() {
                    return Err(Errno::NotDir);
                }
                if !can_write {
                    return Err(Errno::Acces);
                }
                self.room(0, copy.usage().1, old_len)?;
                let node = self.get_mut(to, c)?;
                node.mtime = if keep { copy.mtime } else { now };
                node.data = copy.data;
                return Ok(());
            }
            None => {}
        }
        let (nodes, bytes) = copy.usage();
        self.room(nodes, bytes, 0)?;
        reown(&mut copy, c.uid, gid, (!keep).then_some(now));
        self.children_mut(to_dir, c)?.insert(to_name.clone(), copy);
        Ok(())
    }

    /// 권한을 바꾼다. 파일 주인과 root만 할 수 있다.
    pub fn set_mode(&mut self, p: &[String], mode: u16, c: &Cred) -> Res<()> {
        let node = self.get_mut(p, c)?;
        if c.uid != 0 && c.uid != node.uid {
            return Err(Errno::Other(
                "Operation not permitted",
                "파일 주인(또는 root)만 권한을 바꿀 수 있어요.",
            ));
        }
        node.mode = mode;
        Ok(())
    }
}

/// 링크를 따라가는 횟수 상한(리눅스와 같다).
const MAX_LINK_HOPS: usize = 40;

fn check_readable(node: &Node, c: &Cred) -> Res<()> {
    if !c.allows(node, R) {
        return Err(Errno::Acces);
    }
    if let Data::Dir(ch) = &node.data {
        if !c.allows(node, X) {
            return Err(Errno::Acces);
        }
        ch.values().try_for_each(|n| check_readable(n, c))?;
    }
    Ok(())
}

fn reown(node: &mut Node, uid: u32, gid: u32, now: Option<u64>) {
    node.uid = uid;
    node.gid = gid;
    if let Some(now) = now {
        node.mode &= !0o022;
        node.mtime = now;
    }
    if let Data::Dir(ch) = &mut node.data {
        ch.values_mut().for_each(|n| reown(n, uid, gid, now));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(s: &str) -> Comps {
        normalize(&[], s, 32).unwrap()
    }

    fn user() -> Cred {
        Cred {
            uid: 1000,
            gids: vec![1000],
        }
    }

    fn fs() -> Vfs {
        let mut v = Vfs::new(Limits::default());
        v.seed(&p("/home/u"), Node::dir(0o755, 1000, 1000)).unwrap();
        v.seed(&p("/home/u/a.txt"), Node::file("hi\n", 0o644, 1000, 1000))
            .unwrap();
        v.seed(&p("/etc/secret"), Node::file("x", 0o600, 0, 0))
            .unwrap();
        v
    }

    #[test]
    fn normalize_handles_dots_and_limits() {
        let cwd = vec!["a".to_string(), "b".to_string()];
        assert_eq!(normalize(&cwd, "../c/./d", 32).unwrap(), ["a", "c", "d"]);
        assert_eq!(normalize(&cwd, "/../..", 32).unwrap(), Comps::new());
        assert_eq!(normalize(&cwd, "", 32), Err(Errno::NoEnt));
        assert_eq!(
            normalize(&cwd, &"x".repeat(256), 32),
            Err(Errno::NameTooLong)
        );
        assert_eq!(normalize(&[], &"a/".repeat(33), 32), Err(Errno::TooDeep));
    }

    #[test]
    fn permission_bits_follow_owner_group_other() {
        let n = Node {
            mode: 0o640,
            uid: 5,
            gid: 6,
            mtime: 0,
            data: Data::File(String::new()),
        };
        let cred = |uid, gids: &[u32]| Cred {
            uid,
            gids: gids.to_vec(),
        };
        assert!(cred(5, &[9]).allows(&n, W));
        assert!(cred(7, &[6]).allows(&n, R));
        assert!(!cred(7, &[6]).allows(&n, W));
        assert!(!cred(7, &[9]).allows(&n, R));
        assert!(cred(0, &[0]).allows(&n, W));
    }

    #[test]
    fn read_and_traversal_respect_permissions() {
        let v = fs();
        assert_eq!(v.read(&p("/home/u/a.txt"), &user()).unwrap(), "hi\n");
        assert_eq!(v.read(&p("/etc/secret"), &user()), Err(Errno::Acces));
        assert_eq!(v.read(&p("/etc/secret"), &Cred::root()).unwrap(), "x");
        assert_eq!(v.read(&p("/home"), &user()), Err(Errno::IsDir));
        assert_eq!(v.read(&p("/nope"), &user()), Err(Errno::NoEnt));
        assert_eq!(v.read(&p("/home/u/a.txt/x"), &user()), Err(Errno::NotDir));
    }

    #[test]
    fn writes_need_write_permission_on_parent_and_file() {
        let mut v = fs();
        let u = user();
        v.write(&p("/home/u/b.txt"), "b", false, &u, 1000).unwrap();
        v.write(&p("/home/u/b.txt"), "c", true, &u, 1000).unwrap();
        assert_eq!(v.read(&p("/home/u/b.txt"), &u).unwrap(), "bc");
        assert_eq!(
            v.write(&p("/etc/new"), "x", false, &u, 1000),
            Err(Errno::Acces)
        );
        assert_eq!(
            v.write(&p("/etc/secret"), "x", false, &u, 1000),
            Err(Errno::Acces)
        );
        v.set_mode(&p("/home/u/b.txt"), 0o444, &u).unwrap();
        assert_eq!(
            v.write(&p("/home/u/b.txt"), "x", false, &u, 1000),
            Err(Errno::Acces)
        );
    }

    #[test]
    fn chmod_by_non_owner_is_refused() {
        let mut v = fs();
        // /etc/secret은 root 소유이며 user는 지나갈 수 있지만 주인이 아니다.
        let e = v.set_mode(&p("/etc/secret"), 0o777, &user()).unwrap_err();
        assert_eq!(e.en(), "Operation not permitted");
        assert!(v.set_mode(&p("/etc/secret"), 0o777, &Cred::root()).is_ok());
    }

    #[test]
    fn rename_moves_and_protects() {
        let mut v = fs();
        let u = user();
        v.mkdir(&p("/home/u/d"), &u, 1000).unwrap();
        v.rename(&p("/home/u/a.txt"), &p("/home/u/d/a.txt"), &u)
            .unwrap();
        assert_eq!(v.read(&p("/home/u/a.txt"), &u), Err(Errno::NoEnt));
        assert_eq!(v.read(&p("/home/u/d/a.txt"), &u).unwrap(), "hi\n");
        assert!(v.rename(&p("/home/u/d"), &p("/home/u/d/x"), &u).is_err());
        assert_eq!(
            v.rename(&p("/etc/secret"), &p("/home/u/s"), &u),
            Err(Errno::Acces)
        );
        // 실패해도 원본은 그대로.
        assert!(v.get(&p("/etc/secret"), &Cred::root()).is_ok());
    }

    #[test]
    fn copy_makes_caller_the_owner() {
        let mut v = fs();
        v.seed(&p("/etc/pub"), Node::file("p", 0o644, 0, 0))
            .unwrap();
        v.copy(
            &p("/etc/pub"),
            &p("/home/u/pub"),
            &user(),
            1000,
            false,
            true,
        )
        .unwrap();
        let n = v.get(&p("/home/u/pub"), &user()).unwrap();
        assert_eq!((n.uid, n.gid, n.mode), (1000, 1000, 0o644));
        assert_eq!(
            v.copy(
                &p("/etc/secret"),
                &p("/home/u/s"),
                &user(),
                1000,
                false,
                true
            ),
            Err(Errno::Acces)
        );
    }

    #[test]
    fn size_limits_are_enforced() {
        let lim = Limits {
            max_bytes: 10,
            max_nodes: 4,
            ..Limits::default()
        };
        let mut v = Vfs::new(lim);
        v.seed(&p("/h"), Node::dir(0o777, 1000, 1000)).unwrap();
        let u = user();
        v.write(&p("/h/a"), "123456", false, &u, 1000).unwrap();
        assert_eq!(
            v.write(&p("/h/b"), "12345", false, &u, 1000),
            Err(Errno::NoSpace)
        );
        // 덮어쓰기는 기존 크기만큼 여유가 생긴다.
        v.write(&p("/h/a"), "1234567890", false, &u, 1000).unwrap();
        assert_eq!(
            v.write(&p("/h/a"), "x", true, &u, 1000),
            Err(Errno::NoSpace)
        );
        v.write(&p("/h/a"), "", false, &u, 1000).unwrap();
        v.mkdir(&p("/h/d1"), &u, 1000).unwrap();
        assert_eq!(v.mkdir(&p("/h/d2"), &u, 1000), Err(Errno::NoSpace));
        assert_eq!(
            v.copy(&p("/h/d1"), &p("/h/d3"), &u, 1000, false, true),
            Err(Errno::NoSpace)
        );
    }
}
