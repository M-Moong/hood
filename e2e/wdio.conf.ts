import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import path from "node:path";

import { app } from "./app";

const dataDir = path.join(tmpdir(), "hood-e2e-");
let dir = "";

export const config: WebdriverIO.Config = {
  runner: "local",
  specs: ["./specs/**/*.e2e.ts"],
  maxInstances: 1,
  capabilities: [{ browserName: "tauri" }],
  services: [["tauri", { appBinaryPath: app, driverProvider: "embedded" }]],
  framework: "mocha",
  reporters: ["spec"],
  mochaOpts: { ui: "bdd", timeout: 60_000 },
  logLevel: "warn",
  logLevels: { "tauri-service:window": "error" },

  // 앱이 상속받는 환경 변수: 실제 사용자 데이터 대신 임시 폴더를 쓴다.
  onPrepare() {
    dir = mkdtempSync(dataDir);
    process.env.HOOD_E2E_DATA_DIR = dir;
  },
  onComplete() {
    rmSync(dir, { recursive: true, force: true });
  },
};
