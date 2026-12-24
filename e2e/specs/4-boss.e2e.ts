import { $, $$, browser, expect } from "@wdio/globals";
import { Key } from "webdriverio";
import { go, run, send, shot, skipPluginWait, terminalReady, trackCount } from "../helpers";

const BOSS = 'a[href="/missions/terminal-hoodinal"]';

// STAGE 01~09의 정답. 뒤의 spec들이 열린 미션을 쓰므로 여기서 전부 끝낸다.
const STAGES = [
  ["whoami", "ls", "cat welcome.txt"],
  ["cd ~/Downloads", "cat .whisper", "cd /tmp"],
  ["mkdir Documents/reports", "mv Downloads/report.txt Documents/reports/"].concat(
    "echo done > Documents/reports/memo.txt",
  ),
  [
    "cp Documents/ledger.txt Documents/ledger.bak",
    "rm Downloads/junk.tmp",
    "rm -r Downloads/cache",
  ],
  ["echo plan.txt > answer.txt", "echo root > owner.txt"],
  ["chmod 600 secret.txt", "chmod 644 plan.txt", "chmod u+x hello.sh"],
  ["grep fail visitors.log > fails.txt", "grep fail visitors.log | wc -l > count.txt"].concat(
    "echo done >> memo.txt",
  ),
  [
    "find /srv/shop -name id_rsa > ~/key.txt",
    "find /srv/shop -type f -size +1k > ~/big.txt",
    "find /srv/shop -type f -perm -o+w > ~/open.txt",
  ],
  [
    "for f in keys/*.txt; do cp $f $f.bak; done",
    "cat keys/key17.txt > ~/real.txt",
    "cat trash.list | xargs rm",
  ],
];

const SOLUTION = [
  "mkdir evidence",
  "cp /srv/site/logs/access.log evidence/",
  "mv /srv/site/uploads/.sync.sh evidence/",
  "chmod 600 evidence/.sync.sh",
  "echo 203.0.113.66 > evidence/report.txt",
  "grep 203.0.113.66 evidence/access.log | wc -l >> evidence/report.txt",
  "chmod 644 /srv/site/index.html /srv/site/menu.txt",
  "chmod 600 /srv/site/config.env",
  "rm -r /tmp/.x11-cache",
];

describe("보스 HOODINAL", () => {
  before(skipPluginWait);

  it("전체 초기화(2단계 확인)하면 첫 실행 화면으로 돌아가고 보스는 잠긴다", async () => {
    await go("설정");
    await $("button=전체 초기화").click();
    await $("button=계속").click();
    await $("button=모두 삭제").click();
    await expect($("button=전체 초기화")).toBeDisplayed();
    await go("미션");
    await expect($("button=첫 미션 시작")).toBeDisplayed();
  });

  it("STAGE 09까지 다 깨면 보스가 열린다", async () => {
    await $("button=첫 미션 시작").click();
    // 첫 실행 화면에는 지도가 없다. 시작한 뒤에 0/9와 잠긴 보스를 본다.
    await go("미션");
    expect(await trackCount("Terminal")).toBe("0/9");
    await expect($(BOSS)).not.toExist();
    await $("a=이어하기").click();
    for (const [i, commands] of STAGES.entries()) {
      await expect($(`p=STAGE 0${i + 1}`)).toBeDisplayed();
      await terminalReady();
      if (i === 1) await shot("nav-merged-play");
      for (const cmd of commands) await run(cmd);
      await $("button=다음 스테이지").click();
    }
    await expect($("p=BOSS STAGE · HOODINAL")).toBeDisplayed();
    await terminalReady();
    await expect($("button=힌트 보기")).not.toExist();
    await shot("boss");
  });

  it("확인은 한 번 더 묻고, Esc나 계속하기는 채점 없이 터미널로 돌아간다", async () => {
    await run("mkdir evidence");
    for (const cancel of [() => browser.keys([Key.Escape]), () => $("button=계속하기").click()]) {
      await $("button=확인").click();
      await expect($("button=계속하기")).toBeFocused();
      await shot("boss-confirm");
      await cancel();
      await expect($("dialog")).not.toExist();
      await expect($(".xterm-helper-textarea")).toBeFocused();
      await expect($('[data-testid="hoodman-reaction"]')).not.toExist();
    }
  });

  it("덜 풀고 확인하면 실패 멘트와 함께 새 환경이 된다", async () => {
    await $("button=확인").click();
    await $("button=채점").click();
    await expect($('[data-testid="hoodman-reaction"]')).toHaveText(
      expect.stringMatching(/^목표 7개 중 \d개 달성\./),
    );
    await terminalReady();
    await run("ls");
    await expect($(".xterm-rows")).not.toHaveText(expect.stringContaining("evidence\n"));
    await shot("boss-fail");
  });

  it("증거를 지우면 게임오버, 처음부터 다시 할 수 있다", async () => {
    await send("rm /srv/site/logs/access.log");
    await expect($("h2=GAME OVER")).toBeDisplayed();
    await shot("boss-game-over");
    await $("button=처음부터 다시").click();
    await terminalReady();
  });

  it("다 풀고 확인하면 혼자 격파로 남는다", async () => {
    for (const cmd of SOLUTION) await run(cmd);
    await $("button=확인").click();
    await $("button=채점").click();
    // 다이얼로그 없이 CLEAR 연출 뒤 미션 지도로 간다.
    await expect($("p=CLEAR")).toBeDisplayed();
    await shot("boss-clear");
    await expect($("h1")).toHaveElementProperty("textContent", "미션");
    expect(await trackCount("Terminal")).toBe("9/9");
    expect(await $$(`${BOSS} svg text`).length).toBeGreaterThan(0);
    await browser.pause(500); // 도장이 찍힌 뒤의 지도를 남긴다.
    await shot("nav-merged-map");
  });

  it("남은 스테이지가 없으면 결과 창에는 닫기만 있다", async () => {
    await $('a[href="/missions/terminal-first-steps"]').click();
    await terminalReady();
    for (const cmd of STAGES[0]!.slice(0, -1)) await run(cmd);
    await send(STAGES[0]!.at(-1)!);
    await $("dialog").waitForExist({ timeout: 10_000 });
    await expect($("button=닫기")).toBeFocused();
    expect(await $$("dialog button").length).toBe(1);
    // 버튼 색·포커스 전환이 끝난 뒤 찍는다.
    await browser.pause(400);
    await shot("clear-footer-last");
    await $("button=닫기").click();
    await expect($("dialog")).not.toExist();
  });
});
