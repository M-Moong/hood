import { $, $$, expect } from "@wdio/globals";
import { go } from "../helpers";

describe("명령어 탭", () => {
  it("사이드바로 열고, 검색하면 맞는 명령만 남는다", async () => {
    await go("명령어");
    const search = $('input[type="search"]');
    const all = (await $$("h2").length) as number;
    await search.setValue("nmap");
    await expect($("h2=내부망")).toBeDisplayed();
    expect(await $$("h2").length).toBeLessThan(all);
    await search.setValue("없는명령");
    await expect($("p=맞는 명령이 없어요.")).toBeDisplayed();
  });
});
