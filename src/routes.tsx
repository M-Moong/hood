import type { RouteObject } from "react-router";
import { Layout } from "./components/Layout";
import { Dashboard } from "./pages/Dashboard";
import { Learning } from "./pages/Learning";
import { Lesson } from "./pages/Lesson";
import { Practice } from "./pages/Practice";
import { Progress } from "./pages/Progress";
import { Settings } from "./pages/Settings";

export const routes: RouteObject[] = [
  {
    element: <Layout />,
    children: [
      { index: true, element: <Dashboard /> },
      { path: "learning", element: <Learning /> },
      { path: "learning/:lessonId", element: <Lesson /> },
      { path: "practice", element: <Practice /> },
      // xterm.js가 커서 실습 화면에 들어갈 때 불러온다.
      {
        path: "practice/:labId",
        lazy: async () => ({ Component: (await import("./pages/Lab")).Lab }),
      },
      { path: "progress", element: <Progress /> },
      { path: "settings", element: <Settings /> },
    ],
  },
];
