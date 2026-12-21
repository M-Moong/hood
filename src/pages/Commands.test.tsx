import { fireEvent, render, screen } from "@testing-library/react";
import { Commands } from "./Commands";

test("검색하면 맞는 명령만 남고, 전용 표시는 그 묶음에 붙는다", () => {
  render(<Commands />);
  const search = (value: string) =>
    fireEvent.change(screen.getByRole("searchbox"), { target: { value } });

  search("삭제");
  expect(screen.getByText("1개")).toBeTruthy();
  expect(screen.getByRole("heading", { level: 2 }).textContent).toBe("파일Terminal");

  search("sqlite3");
  expect(screen.getByRole("heading", { level: 2 }).textContent).toBe("DBSQLDB가 있는 미션에서");

  search("대소문자");
  expect(screen.getByRole("heading", { level: 2 }).textContent).toBe("글자 찾고 정리하기Log");

  search("없는명령");
  expect(screen.queryByRole("heading", { level: 2 })).toBeNull();
  expect(screen.getByText("맞는 명령이 없어요.")).toBeTruthy();
});
