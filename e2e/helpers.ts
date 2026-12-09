import { execSync } from "node:child_process";
import { $, browser, expect } from "@wdio/globals";
import { app } from "./app";

// @wdio/tauri-service은 명령마다 창 상태를 tauri-plugin-wdio에서 조회하고, 플러그인이 없으면
// window.__wdio_original_core__를 5초 기다린다. 단일 창 앱이라 필요 없으므로 직접 채워 대기를 없앤다.
// shortcut: 다중 창·IPC 모킹이 필요해지면 tauri-plugin-wdio를 e2e feature로 도입한다.
export const skipPluginWait = () =>
  browser.execute(() => {
    const w = window as unknown as {
      __wdio_original_core__: unknown;
      __TAURI__: { core: unknown };
    };
    w.__wdio_original_core__ = w.__TAURI__.core;
  });

export async function go(label: string) {
  await $(`nav[aria-label="주 메뉴"]`).$(`a=${label}`).click();
  await expect($("h1")).toHaveText(label);
}

/** Dashboard의 전체 진행률 문장("14% 7개 중 1개 완료"). 레슨과 실습을 함께 센다. */
export async function percent() {
  await go("Dashboard");
  return $("p.font-semibold").getText();
}

/** 이 테스트의 앱 프로세스만 찾는다(경로 일치). 사용자가 따로 띄운 Hood와 섞이지 않는다. */
export const appPid = () => execSync(`pgrep -f ${app}`).toString().trim();
export const killApp = () => execSync(`pkill -f ${app}`);
