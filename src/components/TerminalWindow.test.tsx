import { fireEvent, render, screen, within } from "@testing-library/react";
import { vi } from "vitest";
import { TerminalWindow } from "./TerminalWindow";

function setup(maximized = false) {
  const onMaximize = vi.fn();
  const onEnd = vi.fn();
  render(
    <TerminalWindow lab="데모" maximized={maximized} onMaximize={onMaximize} onEnd={onEnd}>
      <p>본문</p>
    </TerminalWindow>,
  );
  return { onMaximize, onEnd };
}

test("제목에 실습 이름이 들어간다", () => {
  setup();
  expect(screen.getByText("Hood Terminal — 데모")).toBeInTheDocument();
});

test("빨강: 확인 후에만 종료, 취소하면 아무 일 없다", () => {
  const { onEnd } = setup();
  fireEvent.click(screen.getByRole("button", { name: "실습 종료" }));
  expect(onEnd).not.toHaveBeenCalled();
  fireEvent.click(screen.getByRole("button", { name: "취소" }));
  expect(screen.queryByRole("alertdialog")).toBeNull();
  fireEvent.click(screen.getAllByRole("button", { name: "실습 종료" })[0]!);
  fireEvent.click(
    within(screen.getByRole("alertdialog")).getByRole("button", { name: "실습 종료" }),
  );
  expect(onEnd).toHaveBeenCalledTimes(1);
});

test("노랑: 본문을 접고 펼친다(마운트는 유지)", () => {
  setup();
  fireEvent.click(screen.getByRole("button", { name: "터미널 접기" }));
  expect(screen.getByText("본문").parentElement!).toHaveClass("hidden");
  fireEvent.click(screen.getByRole("button", { name: "터미널 펼치기" }));
  expect(screen.getByText("본문").parentElement!).not.toHaveClass("hidden");
});

test("초록: 크게 보기, 크게 보는 중 Esc로 복귀", () => {
  const { onMaximize } = setup(true);
  fireEvent.keyDown(screen.getByText("본문"), { key: "Escape" });
  expect(onMaximize).toHaveBeenCalledWith(false);
});

test("초록 버튼은 크게 보기를 요청한다", () => {
  const { onMaximize } = setup();
  fireEvent.click(screen.getByRole("button", { name: "터미널 크게 보기" }));
  expect(onMaximize).toHaveBeenCalledWith(true);
});
