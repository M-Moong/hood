import { mkdirSync, mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import path from "node:path";
import { browser } from "@wdio/globals";

import { app } from "./app";

// 내장 WebDriver 기본 포트(4445)는 다른 작업 공간·e2e 실행과 겹쳐 ECONNREFUSED를 낸다.
// 러너와 워커가 같은 값을 쓰도록 환경 변수에 한 번만 정한다(워커는 상속받는다).
process.env.TAURI_WEBDRIVER_PORT ??= String(20_000 + Math.floor(Math.random() * 20_000));

const dataDir = path.join(tmpdir(), "hood-e2e-");
let dir = "";
const shots = path.resolve(import.meta.dirname, "screenshots");

export const config: WebdriverIO.Config = {
  runner: "local",
  // 1번이 앱을 끄고 2번이 재시작을 확인하므로 따로 둔다. 3번 이후는 한 앱 세션에서 이어 실행한다.
  specs: ["./specs/1-*.e2e.ts", "./specs/2-*.e2e.ts", ["./specs/[3-9]-*.e2e.ts"]],
  maxInstances: 1,
  capabilities: [{ browserName: "tauri" }],
  services: [["tauri", { appBinaryPath: app, driverProvider: "embedded" }]],
  framework: "mocha",
  reporters: ["spec"],
  mochaOpts: { ui: "bdd", timeout: 60_000 },
  logLevel: "warn",
  logLevels: { "tauri-service:window": "error" },

  // 앱이 상속받는 환경 변수: 실제 사용자 데이터 대신 임시 폴더를 쓴다.
  // 실패한 테스트는 화면을 e2e/screenshots/에 남긴다(git에는 올리지 않는다).
  async afterTest(test, _context, { passed }) {
    if (passed) return;
    mkdirSync(shots, { recursive: true });
    const name = test.title.replace(/[^\p{L}\p{N}]+/gu, "_");
    await browser.saveScreenshot(path.join(shots, `${Date.now()}-${name}.png`));
  },

  onPrepare() {
    dir = mkdtempSync(dataDir);
    process.env.HOOD_E2E_DATA_DIR = dir;
  },
  onComplete() {
    rmSync(dir, { recursive: true, force: true });
  },
};
