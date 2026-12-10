import type { RouteObject } from "react-router";
import { Layout } from "./components/Layout";
import { Codex } from "./pages/Codex";
import { Home } from "./pages/Home";
import { Missions } from "./pages/Missions";
import { Progress } from "./pages/Progress";
import { Settings } from "./pages/Settings";

export const routes: RouteObject[] = [
  {
    element: <Layout />,
    children: [
      { index: true, element: <Home /> },
      { path: "missions", element: <Missions /> },
      // xterm.js가 커서 미션 화면에 들어갈 때 불러온다.
      {
        path: "missions/:missionId",
        lazy: async () => ({ Component: (await import("./pages/Mission")).Mission }),
      },
      { path: "codex", element: <Codex /> },
      { path: "progress", element: <Progress /> },
      { path: "settings", element: <Settings /> },
    ],
  },
];
