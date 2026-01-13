"use client";

import { useEventStore } from "@/stores/event-store";
import { formatTimestamp } from "@/lib/utils";
import { ScrollText } from "lucide-react";

export function Logs() {
  const events = useEventStore((state) => state.events);
  const clearEvents = useEventStore((state) => state.clearEvents);

  return (
    <div className="p-8 space-y-6">
      <div className="flex items-center justify-between">
        <div>
          <h1 className="text-3xl font-bold">Logs</h1>
          <p className="text-gray-500 mt-1">
            View all system events and activity
          </p>
        </div>
        {events.length > 0 && (
          <button
            onClick={clearEvents}
            className="px-4 py-2 bg-danger hover:bg-danger-hover rounded-lg transition-colors"
          >
            Clear Logs
          </button>
        )}
      </div>

      {events.length === 0 ? (
        <div className="flex flex-col items-center justify-center py-12 text-center">
          <ScrollText size={48} className="text-gray-600 mb-4" />
          <p className="text-gray-500">No events logged yet</p>
        </div>
      ) : (
        <div className="bg-[var(--card-bg)] rounded-lg border border-[var(--border)] overflow-hidden">
          <div className="overflow-y-auto max-h-[calc(100vh-250px)]">
            <table className="w-full">
              <thead className="bg-[var(--hover-bg)] border-b border-[var(--border)] sticky top-0">
                <tr>
                  <th className="px-6 py-3 text-left text-xs font-medium text-gray-400 uppercase">
                    Timestamp
                  </th>
                  <th className="px-6 py-3 text-left text-xs font-medium text-gray-400 uppercase">
                    Event Type
                  </th>
                  <th className="px-6 py-3 text-left text-xs font-medium text-gray-400 uppercase">
                    Data
                  </th>
                </tr>
              </thead>
              <tbody className="divide-y divide-[var(--border)]">
                {events.map((event) => (
                  <tr
                    key={event.id}
                    className="hover:bg-[var(--hover-bg)] transition-colors"
                  >
                    <td className="px-6 py-4 text-sm text-gray-400 font-mono whitespace-nowrap">
                      {formatTimestamp(event.timestamp)}
                    </td>
                    <td className="px-6 py-4 text-sm font-medium">
                      {event.event.type}
                    </td>
                    <td className="px-6 py-4 text-sm text-gray-400">
                      <pre className="text-xs overflow-x-auto">
                        {JSON.stringify(event.event.data, null, 2)}
                      </pre>
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        </div>
      )}
    </div>
  );
}
