// pnpm ui: 앱 빌드 없이 실제 content/ + 흉내 낸 Tauri 명령으로 화면을 띄운다.
// 흉내 코드는 이 dev 서버가 HTML에 끼워 넣을 뿐이라 `vite build` 산출물에는 들어가지 않는다.
import assert from "node:assert";
import { readdirSync, readFileSync, realpathSync } from "node:fs";
import { createRequire } from "node:module";
import path from "node:path";
import { createServer } from "vite";

const root = path.resolve(import.meta.dirname, "..");
// shortcut: vite의 선택 peer로 이미 설치된 yaml을 빌려 쓴다. 안 잡히면 devDependency로 추가.
const { parse } = createRequire(
  realpathSync(createRequire(import.meta.url).resolve("vite/package.json")),
)("yaml");
const read = (...p) => readFileSync(path.join(root, "content", ...p), "utf8");
const ls = (...p) => readdirSync(path.join(root, "content", ...p));

function load() {
  const lessons = {};
  for (const dir of ls())
    for (const f of dir.includes(".") ? [] : ls(dir).filter((f) => f.endsWith(".md"))) {
      const [, front, body] = read(dir, f).match(/^---\n([\s\S]*?)\n---\n([\s\S]*)$/);
      lessons[parse(front).id] = body;
    }
  const tracks = parse(read("missions", "tracks.yaml")).map((t) => ({
    ...t,
    missions: (ls("missions").includes(t.id) ? ls("missions", t.id) : [])
      .filter((f) => f.endsWith(".yaml"))
      .map((f) => {
        const m = parse(read("missions", t.id, f));
        const cards = (m.cards ?? []).map((c) => {
          if (c.more) assert(lessons[c.more], `${f}: 레슨 ${c.more} 없음`);
          return { command: "", figure: [], ...c, more: c.more ? lessons[c.more] : null };
        });
        for (const c of cards) c.figure = c.figure.map((p) => ({ accent: false, ...p }));
        return { placement: false, ...m, id: path.basename(f, ".yaml"), cards };
      })
      .sort((a, b) => a.placement - b.placement || a.order - b.order),
  }));
  assert(
    tracks.some((t) => t.missions.length),
    "content/missions에서 미션을 못 읽음",
  );
  const tones = Object.fromEntries(
    ls("tones")
      .flatMap((f) => parse(read("tones", f)))
      .map((v) => [v.line.trimEnd(), v]),
  );
  return { tracks, tones, fail: parse(read("missions", "fail-lines.yaml")) };
}

const server = await createServer({
  root,
  server: { port: 1430, strictPort: false },
  plugins: [
    {
      name: "hood-ui-mock",
      apply: "serve",
      transformIndexHtml: () => [
        // 아래 스크립트가 커서 index.html의 charset이 뒤로 밀린다: 앞에 다시 적어야 한글이 안 깨진다.
        { tag: "meta", attrs: { charset: "utf-8" }, injectTo: "head-prepend" },
        {
          tag: "script",
          injectTo: "head-prepend",
          // 새로 고칠 때마다 content/를 다시 읽는다.
          children: readFileSync(path.join(root, "scripts/ui/mock.js"), "utf8").replace(
            "= __DATA__",
            () => "= " + JSON.stringify(load()).replaceAll("<", "\\u003c"),
          ),
        },
      ],
    },
  ],
});
load();
await server.listen();
server.printUrls();
