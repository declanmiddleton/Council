"use client";

import {
  LayoutDashboard,
  Radio,
  Terminal,
  Hammer,
  Wrench,
  ScrollText,
  Settings as SettingsIcon,
} from "lucide-react";
import { useViewStore, ViewType } from "@/stores/view-store";
import { cn } from "@/lib/utils";

interface NavItem {
  id: ViewType;
  label: string;
  icon: React.ElementType;
}

const navItems: NavItem[] = [
  { id: "dashboard", label: "Dashboard", icon: LayoutDashboard },
  { id: "listeners", label: "Listeners", icon: Radio },
  { id: "sessions", label: "Sessions", icon: Terminal },
  { id: "payloads", label: "Payloads", icon: Hammer },
  { id: "tools", label: "Tools", icon: Wrench },
  { id: "logs", label: "Logs", icon: ScrollText },
  { id: "settings", label: "Settings", icon: SettingsIcon },
];

export function Sidebar() {
  const { currentView, setView } = useViewStore();

  return (
    <aside className="w-64 bg-[var(--sidebar-bg)] border-r border-[var(--border)] flex flex-col">
      <div className="p-6 border-b border-[var(--border)]">
        <h1 className="text-2xl font-bold text-primary">Council</h1>
        <p className="text-xs text-gray-500 mt-1">
          Penetration Testing Platform
        </p>
      </div>

      <nav className="flex-1 p-4 space-y-2">
        {navItems.map((item) => {
          const Icon = item.icon;
          const isActive = currentView === item.id;

          return (
            <button
              key={item.id}
              onClick={() => setView(item.id)}
              className={cn(
                "w-full flex items-center gap-3 px-4 py-3 rounded-lg transition-colors",
                "hover:bg-[var(--hover-bg)]",
                isActive
                  ? "bg-primary/10 text-primary"
                  : "text-gray-400 hover:text-gray-200"
              )}
            >
              <Icon size={20} />
              <span className="font-medium">{item.label}</span>
            </button>
          );
        })}
      </nav>

      <div className="p-4 border-t border-[var(--border)]">
        <div className="text-xs text-gray-500">
          <div className="flex items-center justify-between mb-1">
            <span>Engine Status</span>
            <span className="w-2 h-2 rounded-full bg-success animate-pulse"></span>
          </div>
          <div className="text-gray-600">v0.1.0</div>
        </div>
      </div>
    </aside>
  );
}
