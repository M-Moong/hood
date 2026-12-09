import { $, $$, browser, expect } from "@wdio/globals";
import { go, skipPluginWait } from "../helpers";

/** 입력 칸에 글을 넣는다. WebDriver 키 입력은 macOS 웹뷰에서 특수문자가 빠지므로 React가 읽는 방식으로 직접 설정한다. */
const fill = (id: string, text: string) =>
  browser.execute(
    (inputId, value) => {
      const el = document.getElementById(inputId) as HTMLInputElement;
      Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value")!.set!.call(el, value);
      el.dispatchEvent(new Event("input", { bubbles: true }));
    },
    id,
    text,
  );

async function login(username: string, password: string) {
  await fill("sqli-user", username);
  await fill("sqli-pass", password);
  await $("button=로그인").click();
}

const done = (n: number) => expect($("h2*=목표")).toHaveText(`목표 (${n}/4)`);

describe("Practice Lab — 로그인 SQL 인젝션", () => {
  before(skipPluginWait);

  it("가짜 브라우저가 열리고 주소창은 입력할 수 없다", async () => {
    await go("Practice Lab");
    await $("a*=SQL 인젝션").click();
    await expect($('[data-testid="address-bar"]')).toHaveText(
      expect.stringContaining("hood.lab/login"),
    );
    await expect($("input[type='url'], input[aria-label*='주소']")).not.toExist();
    await done(0);
  });

  it("정상 로그인 실패 → 쿼리 로그 읽기", async () => {
    await login("hoodman", "1234");
    await expect($('[aria-label="서버 응답 화면"]')).toHaveText(
      expect.stringContaining("틀렸어요"),
    );
    await expect($("pre[aria-label='응답']")).toHaveText(expect.stringContaining("401"));
    await done(1);
    await $("button=서버 쿼리 로그 열기").click();
    await expect($("pre*=username = 'hoodman'")).toBeDisplayed();
    await done(2);
  });

  it("인젝션으로 admin 로그인", async () => {
    await login("admin' --", "아무거나");
    await expect($('[aria-label="서버 응답 화면"]')).toHaveText(
      expect.stringContaining("admin 님"),
    );
    await done(3);
  });

  it("안전한 코드로 바꾸면 같은 입력이 막히고 실습이 완료된다", async () => {
    await $("button=안전한 코드").click();
    await expect($("p*=안전한 코드로 돌아가요")).toBeDisplayed();
    await login("admin' --", "아무거나");
    await expect($('[aria-label="서버 응답 화면"]')).toHaveText(
      expect.stringContaining("틀렸어요"),
    );
    await done(4);
    await expect($("p*=허락받은 연습 환경")).toBeDisplayed();
  });

  it("초기화하면 처음으로 돌아가고, 세 실습 모두 목록과 Progress에 완료로 남는다", async () => {
    await $("button=처음부터 다시").click();
    await $("button=초기화").click();
    await done(0);
    await expect($("p*=취약한 코드로 돌아가요")).toBeDisplayed();
    await go("Practice Lab");
    await expect($$("span=완료")).toBeElementsArrayOfSize(3);
    await go("Progress");
    const history = await $$("ul li").map((li) => li.getText());
    expect(history.filter((t) => /SQL 인젝션/.test(t))).toHaveLength(1);
  });
});
