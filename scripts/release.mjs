// 사용: pnpm release <x.y.z>. 버전·CHANGELOG·Cargo.lock을 고쳐 커밋한다. 태그·push는 하지 않는다.
import { execFileSync } from "node:child_process";
import { readFileSync, writeFileSync } from "node:fs";

process.chdir(new URL("..", import.meta.url).pathname);
const run = (cmd, ...args) => execFileSync(cmd, args, { stdio: "inherit" });
const fail = (message) => {
  console.error(`release: ${message}`);
  process.exit(1);
};

const version = process.argv[2] ?? "";
if (!/^(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)$/.test(version))
  fail("버전은 x.y.z 형식이어야 합니다.");
if (execFileSync("git", ["status", "--porcelain"], { encoding: "utf8" }).trim())
  fail("작업 트리에 커밋하지 않은 변경이 있습니다.");

const changelog = readFileSync("CHANGELOG.md", "utf8");
if (changelog.includes(`## [${version}]`)) fail(`CHANGELOG에 이미 ${version} 절이 있습니다.`);
const unreleased =
  /^## \[Unreleased\]\n([\s\S]*?)(?=^## \[|(?![\s\S]))/m.exec(changelog)?.[1] ?? "";
if (!/^(?!#)\s*\S/m.test(unreleased)) fail("CHANGELOG의 [Unreleased]가 비어 있습니다.");

const cargo = readFileSync("Cargo.toml", "utf8");
const nextCargo = cargo.replace(/(\[workspace\.package\]\nversion = ")[^"]*/, `$1${version}`);
if (!cargo.includes("[workspace.package]\nversion = "))
  fail("Cargo.toml [workspace.package]의 version을 찾지 못했습니다.");

const now = new Date();
const date = [now.getFullYear(), now.getMonth() + 1, now.getDate()]
  .map((n) => String(n).padStart(2, "0"))
  .join("-");
const files = ["Cargo.toml", "Cargo.lock", "CHANGELOG.md"];
try {
  writeFileSync("Cargo.toml", nextCargo);
  writeFileSync(
    "CHANGELOG.md",
    changelog.replace("## [Unreleased]", `## [Unreleased]\n\n## [${version}] — ${date}`),
  );
  run("cargo", "check", "--workspace");
  run("git", "add", ...files);
  run("git", "commit", "-m", `chore: release v${version}`);
} catch (error) {
  // 시작할 때 작업 트리가 깨끗했으므로 되돌려도 잃는 것이 없다.
  run("git", "restore", "--staged", "--worktree", ...files);
  fail(error.message);
}
