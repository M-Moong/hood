import { execSync } from "node:child_process";
import { mkdirSync } from "node:fs";
import path from "node:path";
import { $, browser, expect } from "@wdio/globals";
import { Key } from "webdriverio";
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

const menu = {
  미션: "/missions",
  "개념 도감": "/codex",
  명령어: "/commands",
  설정: "/settings",
} as const;

/** 사이드바 라벨은 짧게 줄여 쓰므로 글자 대신 주소로 고른다. */
export async function go(label: keyof typeof menu) {
  await $(`nav[aria-label="주 메뉴"] a[href="${menu[label]}"]`).click();
  // 미션 지도의 h1은 화면에 안 보여(sr-only) getText 대신 textContent로 본다.
  await expect($("h1")).toHaveElementProperty("textContent", label);
}

export const term = () => $(".xterm-rows");
const prompts = async () => ((await term().getText()).match(/rookie@/g) ?? []).length;

export async function terminalReady() {
  await term().waitForExist({ timeout: 10_000 });
  // 시작 연출(2~3초)이 끝나야 프롬프트가 나온다.
  await browser.waitUntil(async () => (await prompts()) > 0, { timeout: 10_000 });
}

/**
 * 명령 한 줄을 입력하고 프롬프트가 다시 나올 때까지 기다린다(처리 중 입력은 버려진다).
 * WebDriver의 키 입력은 macOS 웹뷰에서 공백·대문자가 xterm에 닿지 않아, 글자는 붙여넣기로 넣고 Enter만 키로 보낸다.
 */
export async function run(line: string) {
  const before = await prompts();
  await send(line);
  await browser.waitUntil(async () => (await prompts()) > before, {
    timeoutMsg: `"${line}" 뒤에 프롬프트가 나오지 않음`,
  });
}

/** 기다리지 않고 한 줄을 넣는다(게임오버처럼 프롬프트가 다시 나오지 않을 때). */
export async function send(line: string) {
  await browser.execute((text) => {
    const dt = new DataTransfer();
    dt.setData("text/plain", text);
    const paste = new ClipboardEvent("paste", {
      clipboardData: dt,
      bubbles: true,
      cancelable: true,
    });
    // 힌트 버튼 등을 누른 뒤에는 Enter가 터미널로 가도록 먼저 포커스를 준다.
    const input = document.querySelector<HTMLTextAreaElement>(".xterm-helper-textarea")!;
    input.focus();
    input.dispatchEvent(paste);
  }, line);
  await browser.keys([Key.Enter]);
}

/** 스테이지 클리어 결과 창을 닫는다. */
export async function closeResult() {
  await $("dialog").waitForExist({ timeout: 10_000 });
  await $("button=닫기").click();
  await $("dialog").waitForExist({ reverse: true });
}

/** 트랙 구역의 "n/m" 표시. */
export const trackCount = (title: string) =>
  $(`section[aria-label="${title}"] h2 + span`).getText();

// 검수용 화면은 저장소 루트 screenshots/에 남긴다(git 제외).
export async function shot(name: string) {
  const dir = path.resolve(import.meta.dirname, "../screenshots");
  mkdirSync(dir, { recursive: true });
  await browser.saveScreenshot(path.join(dir, `${name}.png`));
}

/** 이 테스트의 앱 프로세스만 찾는다(경로 일치). 사용자가 따로 띄운 Hood와 섞이지 않는다. */
export const appPid = () => execSync(`pgrep -f ${app}`).toString().trim();
export const killApp = () => execSync(`pkill -f ${app}`);

/** Cmd + 키 조합. WebDriver의 수식 키 입력은 macOS 웹뷰에 닿지 않아 이벤트를 직접 보낸다. */
export const zoom = (key: "+" | "-" | "0") =>
  browser.execute((k) => {
    window.dispatchEvent(new KeyboardEvent("keydown", { key: k, metaKey: true }));
  }, key);

export const rootFontSize = () =>
  browser.execute(() => parseFloat(getComputedStyle(document.documentElement).fontSize));
