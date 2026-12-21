import { Navigate, type RouteObject } from "react-router";
import { Layout } from "./components/Layout";
import { RouteError } from "./components/RouteError";
import { Codex } from "./pages/Codex";
import { Commands } from "./pages/Commands";
import { Home } from "./pages/Home";
import { Missions } from "./pages/Missions";
import { Settings } from "./pages/Settings";

export const routes: RouteObject[] = [
  {
    element: <Layout />,
    errorElement: <RouteError />,
    children: [
      { index: true, element: <Navigate to="/missions" replace /> },
      { path: "home", element: <Home /> },
      { path: "missions", element: <Missions /> },
      // xterm.js가 커서 미션 화면에 들어갈 때 불러온다.
      {
        path: "missions/:missionId",
        lazy: async () => ({ Component: (await import("./pages/Mission")).Mission }),
      },
      { path: "codex", element: <Codex /> },
      { path: "commands", element: <Commands /> },
      { path: "progress", element: <Navigate to="/missions" replace /> },
      { path: "settings", element: <Settings /> },
    ],
  },
];
