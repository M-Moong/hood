import ubuntu from "./ls.ubuntu24.json";
import { columns } from "./screenText";

// 기대값은 ubuntu:24.04의 GNU ls 9.4를 `stty cols N; ls -T0`로 돌려 뽑았다.
const cases = Object.entries(ubuntu).flatMap(([dir, { names, out }]) =>
  Object.entries(out).map(([cols, want]) => [dir, Number(cols), names, want] as const),
);

test.each(cases)("ls 배치: %s %i칸", (_, cols, names, want) => {
  const got = columns(`\x1d${names.join("\x1f")}\x1d`, cols);
  expect(got.replace(/ +$/gm, "")).toBe(want);
});

test("목록 밖의 글은 두고, 잘려서 닫히지 않은 목록도 배치한다", () => {
  expect(columns("x:\n\x1da\x1fb\x1d\ny\n", 80)).toBe("x:\na  b\ny\n");
  expect(columns("\x1da\x1fb", 80)).toBe("a  b");
});
