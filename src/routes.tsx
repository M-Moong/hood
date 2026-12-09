import type { RouteObject } from "react-router";
import { Layout } from "./components/Layout";
import { Dashboard } from "./pages/Dashboard";
import { EmptyPage } from "./pages/EmptyPage";
import { ko } from "./i18n/ko";

export const routes: RouteObject[] = [
  {
    element: <Layout />,
    children: [
      { index: true, element: <Dashboard /> },
      { path: "learning", element: <EmptyPage title={ko.nav.learning} /> },
      { path: "practice", element: <EmptyPage title={ko.nav.practice} /> },
      { path: "progress", element: <EmptyPage title={ko.nav.progress} /> },
      { path: "settings", element: <EmptyPage title={ko.nav.settings} /> },
    ],
  },
];
