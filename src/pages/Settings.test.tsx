import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { fireEvent, render, screen } from "@testing-library/react";
import { MemoryRouter } from "react-router";
import { vi } from "vitest";
import * as api from "@/lib/api";
import { Settings } from "./Settings";

vi.mock("@/lib/api");

function open() {
  vi.mocked(api.checkUpdate).mockResolvedValue(null);
  render(
    <QueryClientProvider client={new QueryClient()}>
      <MemoryRouter>
        <Settings />
      </MemoryRouter>
    </QueryClientProvider>,
  );
}

test("확대는 단축키 안내 한 줄뿐이고 설정 묶음은 내 데이터·업데이트·안내다", async () => {
  open();
  expect(screen.getByText("확대·축소: Ctrl +/-, 초기화: Ctrl 0")).toBeInTheDocument();
  expect(screen.queryByRole("radio")).not.toBeInTheDocument();
  for (const name of ["내 데이터", "업데이트", "안내"])
    expect(screen.getByRole("region", { name })).toBeInTheDocument();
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

test("가져오기는 확인한 뒤에만 파일 내용을 보내고, 거절되면 알린다", async () => {
  vi.mocked(api.importProgress).mockRejectedValue("import_version");
  open();
  const pick = () =>
    fireEvent.change(screen.getByTestId("import-file"), {
      target: { files: [new File(["{}"], "a.json")] },
    });

  pick();
  fireEvent.click(screen.getByRole("button", { name: "취소" }));
  expect(api.importProgress).not.toHaveBeenCalled();

  pick();
  fireEvent.click(screen.getByRole("button", { name: "덮어쓰기" }));
  expect(await screen.findByRole("alert")).toHaveTextContent("읽을 수 없는 버전");
  expect(vi.mocked(api.importProgress).mock.calls[0]?.[0]).toBe("{}");
});
