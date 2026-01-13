"use client";

import { Sidebar } from "@/components/sidebar";
import { Dashboard } from "@/components/views/dashboard";
import { Listeners } from "@/components/views/listeners";
import { Sessions } from "@/components/views/sessions";
import { Payloads } from "@/components/views/payloads";
import { Tools } from "@/components/views/tools";
import { Logs } from "@/components/views/logs";
import { Settings } from "@/components/views/settings";
import { useViewStore } from "@/stores/view-store";

export default function Home() {
  const currentView = useViewStore((state) => state.currentView);

  const renderView = () => {
    switch (currentView) {
      case "dashboard":
        return <Dashboard />;
      case "listeners":
        return <Listeners />;
      case "sessions":
        return <Sessions />;
      case "payloads":
        return <Payloads />;
      case "tools":
        return <Tools />;
      case "logs":
        return <Logs />;
      case "settings":
        return <Settings />;
      default:
        return <Dashboard />;
    }
  };

  return (
    <div className="flex h-screen w-screen overflow-hidden">
      <Sidebar />
      <main className="flex-1 overflow-auto">{renderView()}</main>
    </div>
  );
}
