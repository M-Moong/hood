import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { fireEvent, render, screen } from "@testing-library/react";
import { vi } from "vitest";
import * as api from "@/lib/api";
import { Settings } from "./Settings";

vi.mock("@/lib/api");

function open() {
  vi.mocked(api.getSettings).mockResolvedValue({ fontSize: "medium", progressView: "cards" });
  vi.mocked(api.checkUpdate).mockResolvedValue(null);
  render(
    <QueryClientProvider client={new QueryClient()}>
      <Settings />
    </QueryClientProvider>,
  );
}

test("설정은 화면 크기·내 데이터·업데이트뿐이다. 테마 항목은 없다(다크 전용)", async () => {
  open();
  expect(await screen.findByRole("group", { name: "화면 크기" })).toBeInTheDocument();
  expect(screen.getAllByRole("group")).toHaveLength(3);
  expect(screen.queryByText("테마")).not.toBeInTheDocument();
});

test("내보내면 저장한 파일 경로를 알려 준다", async () => {
  vi.mocked(api.exportProgress).mockResolvedValue("/exports/hood.json");
  open();
  fireEvent.click(await screen.findByRole("button", { name: "JSON 내보내기" }));
  expect(await screen.findByRole("status")).toHaveTextContent("저장한 파일: /exports/hood.json");
});

test("내보내기에 실패하면 알려 준다", async () => {
  vi.mocked(api.exportProgress).mockRejectedValue(new Error("storage"));
  open();
  fireEvent.click(await screen.findByRole("button", { name: "JSON 내보내기" }));
  expect(await screen.findByRole("alert")).toHaveTextContent("내보내지 못했습니다.");
});

test("전체 초기화는 두 번 확인한 뒤에만 지운다", async () => {
  vi.mocked(api.resetAll).mockResolvedValue();
  open();
  fireEvent.click(await screen.findByRole("button", { name: "전체 초기화" }));
  expect(screen.getByRole("button", { name: "취소" })).toHaveFocus();
  fireEvent.click(screen.getByRole("button", { name: "계속" }));
  expect(api.resetAll).not.toHaveBeenCalled();
  fireEvent.click(screen.getByRole("button", { name: "모두 삭제" }));
  expect(await screen.findByRole("button", { name: "전체 초기화" })).toBeInTheDocument();
  expect(api.resetAll).toHaveBeenCalledOnce();
});

test("업데이트를 직접 확인하면 결과를 알려 준다", async () => {
  open();
  fireEvent.click(await screen.findByRole("button", { name: "업데이트 확인" }));
  expect(await screen.findByText("최신 버전이에요.")).toBeInTheDocument();
});
