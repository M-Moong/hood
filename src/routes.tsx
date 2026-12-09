import type { RouteObject } from "react-router";
import { Layout } from "./components/Layout";
import { Dashboard } from "./pages/Dashboard";
import { EmptyPage } from "./pages/EmptyPage";
import { Learning } from "./pages/Learning";
import { Lesson } from "./pages/Lesson";
import { Progress } from "./pages/Progress";
import { Settings } from "./pages/Settings";
import { ko } from "./i18n/ko";

export const routes: RouteObject[] = [
  {
    element: <Layout />,
    children: [
      { index: true, element: <Dashboard /> },
      { path: "learning", element: <Learning /> },
      { path: "learning/:lessonId", element: <Lesson /> },
      { path: "practice", element: <EmptyPage title={ko.nav.practice} /> },
      { path: "progress", element: <Progress /> },
      { path: "settings", element: <Settings /> },
    ],
  },
];
