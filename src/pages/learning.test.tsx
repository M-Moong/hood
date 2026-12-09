import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import type { ReactNode } from "react";
import { createMemoryRouter, RouterProvider } from "react-router";
import { vi } from "vitest";
import * as api from "@/lib/api";
import { Lesson } from "./Lesson";
import { Progress } from "./Progress";

vi.mock("@/lib/api");

const learning: api.Learning = {
  courses: [
    {
      id: "c",
      title: "과정",
      description: "설명",
      lessons: [
        { id: "a", title: "첫 레슨", minutes: 1 },
        { id: "b", title: "둘째 레슨", minutes: 1 },
      ],
    },
  ],
  completions: [],
  recent: [],
};

function show(element: ReactNode) {
  const router = createMemoryRouter([{ path: "/learning/:lessonId", element }], {
    initialEntries: ["/learning/a"],
  });
  render(
    <QueryClientProvider client={new QueryClient()}>
      <RouterProvider router={router} />
    </QueryClientProvider>,
  );
}

beforeEach(() => {
  vi.resetAllMocks();
  vi.mocked(api.getLearning).mockResolvedValue(learning);
  vi.mocked(api.listLabs).mockResolvedValue([]);
});

test("완료 처리하면 저장하고 완료 상태를 표시한다. 원시 HTML은 렌더링하지 않는다", async () => {
  vi.mocked(api.openLesson).mockResolvedValue('본문\n\n<img src="x" onerror="alert(1)">');
  vi.mocked(api.completeLesson).mockImplementation(async () => {
    vi.mocked(api.getLearning).mockResolvedValue({
      ...learning,
      completions: [{ lessonId: "a", at: 0 }],
    });
  });
  show(<Lesson />);

  await screen.findByText("본문");
  expect(document.querySelector("img")).toBeNull();
  fireEvent.click(screen.getByRole("button", { name: "학습 완료" }));
  expect(await screen.findByRole("status")).toHaveTextContent("완료한 레슨입니다");
  expect(api.completeLesson).toHaveBeenCalledWith("a");
  expect(screen.getByRole("link", { name: "다음" })).toHaveAttribute("href", "/learning/b");
});

test("전체 초기화는 두 번 확인해야 실행하고, 취소할 수 있다", async () => {
  vi.mocked(api.resetAll).mockResolvedValue();
  show(<Progress />);
  const click = (name: string) => fireEvent.click(screen.getByRole("button", { name }));

  await screen.findByRole("button", { name: "전체 초기화" });
  click("전체 초기화");
  click("계속");
  expect(screen.getByRole("button", { name: "취소" })).toHaveFocus();
  click("취소");
  expect(api.resetAll).not.toHaveBeenCalled();

  click("전체 초기화");
  click("계속");
  expect(api.resetAll).not.toHaveBeenCalled();
  click("모두 삭제");
  await waitFor(() => expect(api.resetAll).toHaveBeenCalledTimes(1));
});
