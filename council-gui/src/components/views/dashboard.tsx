"use client";

import { useQuery } from "@tanstack/react-query";
import { apiClient } from "@/lib/api-client";
import { useEventStore } from "@/stores/event-store";
import { useEffect } from "react";
import { Activity, Radio, Terminal, Shield, Clock } from "lucide-react";
import { formatRelativeTime } from "@/lib/utils";

export function Dashboard() {
  const { data: stats, isLoading } = useQuery({
    queryKey: ["stats"],
    queryFn: () => apiClient.getStats(),
    refetchInterval: 5000,
  });

  const events = useEventStore((state) => state.events);
  const addEvent = useEventStore((state) => state.addEvent);

  useEffect(() => {
    const unsubscribe = apiClient.onEvent((event) => {
      addEvent(event);
    });

    return unsubscribe;
  }, [addEvent]);

  if (isLoading) {
    return (
      <div className="flex items-center justify-center h-full">
        <div className="text-gray-500">Loading...</div>
      </div>
    );
  }

  return (
    <div className="p-8 space-y-6">
      <div>
        <h1 className="text-3xl font-bold">Dashboard</h1>
        <p className="text-gray-500 mt-1">
          Overview of your penetration testing engagement
        </p>
      </div>

      {/* Stats Grid */}
      <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-4 gap-6">
        <StatCard
          icon={Terminal}
          label="Active Sessions"
          value={stats?.active_sessions ?? 0}
          total={stats?.total_sessions ?? 0}
          color="text-success"
        />
        <StatCard
          icon={Radio}
          label="Running Listeners"
          value={stats?.running_listeners ?? 0}
          total={stats?.total_listeners ?? 0}
          color="text-primary"
        />
        <StatCard
          icon={Shield}
          label="Compromised Hosts"
          value={stats?.active_sessions ?? 0}
          color="text-warning"
        />
        <StatCard
          icon={Activity}
          label="Managed Tools"
          value={stats?.managed_tools ?? 0}
          color="text-gray-400"
        />
      </div>

      {/* Live Event Feed */}
      <div className="bg-[var(--card-bg)] rounded-lg border border-[var(--border)] overflow-hidden">
        <div className="p-4 border-b border-[var(--border)] flex items-center gap-2">
          <Clock size={18} />
          <h2 className="font-semibold">Live Event Feed</h2>
        </div>

        <div className="h-[500px] overflow-y-auto">
          {events.length === 0 ? (
            <div className="flex items-center justify-center h-full text-gray-500">
              No events yet
            </div>
          ) : (
            <div className="divide-y divide-[var(--border)]">
              {events.slice(0, 100).map((event) => (
                <EventItem key={event.id} event={event} />
              ))}
            </div>
          )}
        </div>
      </div>
    </div>
  );
}

interface StatCardProps {
  icon: React.ElementType;
  label: string;
  value: number;
  total?: number;
  color?: string;
}

function StatCard({ icon: Icon, label, value, total, color }: StatCardProps) {
  return (
    <div className="bg-[var(--card-bg)] rounded-lg border border-[var(--border)] p-6">
      <div className="flex items-center gap-3 mb-4">
        <Icon size={24} className={color ?? "text-gray-400"} />
        <span className="text-sm text-gray-500">{label}</span>
      </div>
      <div className="text-3xl font-bold">
        {value}
        {total !== undefined && (
          <span className="text-lg text-gray-500 ml-2">/ {total}</span>
        )}
      </div>
    </div>
  );
}

function EventItem({ event }: { event: any }) {
  const getEventIcon = (type: string) => {
    if (type.includes("Session")) return Terminal;
    if (type.includes("Listener")) return Radio;
    if (type.includes("Command")) return Activity;
    return Activity;
  };

  const Icon = getEventIcon(event.event.type);

  return (
    <div className="p-4 hover:bg-[var(--hover-bg)] transition-colors">
      <div className="flex items-start gap-3">
        <Icon size={16} className="mt-0.5 text-gray-500" />
        <div className="flex-1 min-w-0">
          <div className="flex items-center justify-between gap-2">
            <span className="font-medium text-sm">{event.event.type}</span>
            <span className="text-xs text-gray-500">
              {formatRelativeTime(event.timestamp)}
            </span>
          </div>
          <pre className="text-xs text-gray-400 mt-1 overflow-x-auto">
            {JSON.stringify(event.event.data, null, 2)}
          </pre>
        </div>
      </div>
    </div>
  );
}
