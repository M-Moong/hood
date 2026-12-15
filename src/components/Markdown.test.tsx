import { render } from "@testing-library/react";
import { expect, test } from "vitest";
import { Markdown } from "./Markdown";

test("코드 블록은 줄을 바꾸지 않으므로 키보드로 스크롤할 수 있게 포커스를 받는다", () => {
  const line = "-rw-r----- 1 root adm 7906 Dec  9 09:00 /var/log/auth.log";
  const { container } = render(<Markdown>{"```\n" + line + "\n```"}</Markdown>);
  const pre = container.querySelector("pre")!;
  expect(pre).toHaveAttribute("tabindex", "0");
  expect(pre.textContent).toBe(line + "\n");
});
