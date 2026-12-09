import { BookOpen, FlaskConical, LayoutDashboard, Settings, TrendingUp } from "lucide-react";
import { NavLink, Outlet } from "react-router";
import { ko } from "@/i18n/ko";
import { useApplySettings } from "@/lib/settings";
import { cn } from "@/lib/utils";

const items = [
  { to: "/", label: ko.nav.dashboard, icon: LayoutDashboard },
  { to: "/learning", label: ko.nav.learning, icon: BookOpen },
  { to: "/practice", label: ko.nav.practice, icon: FlaskConical },
  { to: "/progress", label: ko.nav.progress, icon: TrendingUp },
  { to: "/settings", label: ko.nav.settings, icon: Settings },
];

export function Layout() {
  useApplySettings();
  return (
    <div className="flex h-full">
      <nav
        aria-label={ko.sidebarLabel}
        className="flex w-52 shrink-0 flex-col gap-1 border-r border-border bg-panel p-2"
      >
        <div className="flex items-center gap-2 px-2 py-3">
          <img src="/hoodman-icon.svg" alt="" className="size-6 rounded-md" />
          <span className="text-[1rem] font-semibold">{ko.appName}</span>
        </div>
        {items.map(({ to, label, icon: Icon }) => (
          <NavLink
            key={to}
            to={to}
            end={to === "/"}
            className={({ isActive }) =>
              cn(
                "flex h-8 items-center gap-2 rounded-md px-2 text-secondary hover:bg-raised hover:text-primary focus-visible:outline-2 focus-visible:outline-accent",
                isActive && "bg-raised text-primary shadow-[inset_2px_0_0_var(--accent)]",
              )
            }
          >
            <Icon className="size-4" aria-hidden />
            {label}
          </NavLink>
        ))}
      </nav>
      <main className="flex-1 overflow-auto p-6">
        <Outlet />
      </main>
    </div>
  );
}
