"use client";

import { useQuery, useMutation, useQueryClient } from "@tanstack/react-query";
import { apiClient, SessionMetadata } from "@/lib/api-client";
import { useState } from "react";
import { Terminal, ChevronRight, Activity } from "lucide-react";
import { formatRelativeTime, getStateColor, getPrivilegeColor } from "@/lib/utils";
import { SessionWorkspace } from "./session-workspace";

export function Sessions() {
  const [selectedSession, setSelectedSession] = useState<string | null>(null);
  const queryClient = useQueryClient();

  const { data: sessions, isLoading } = useQuery({
    queryKey: ["sessions"],
    queryFn: () => apiClient.listSessions(),
    refetchInterval: 3000,
  });

  if (selectedSession) {
    const session = sessions?.find((s) => s.id === selectedSession);
    if (session) {
      return (
        <SessionWorkspace
          session={session}
          onClose={() => setSelectedSession(null)}
        />
      );
    }
  }

  return (
    <div className="p-8 space-y-6">
      <div>
        <h1 className="text-3xl font-bold">Sessions</h1>
        <p className="text-gray-500 mt-1">
          Manage active and historical sessions
        </p>
      </div>

      {isLoading ? (
        <div className="flex items-center justify-center py-12">
          <div className="text-gray-500">Loading sessions...</div>
        </div>
      ) : sessions?.length === 0 ? (
        <div className="flex flex-col items-center justify-center py-12 text-center">
          <Terminal size={48} className="text-gray-600 mb-4" />
          <p className="text-gray-500">No active sessions</p>
          <p className="text-sm text-gray-600 mt-2">
            Sessions will appear here when targets connect to your listeners
          </p>
        </div>
      ) : (
        <div className="bg-[var(--card-bg)] rounded-lg border border-[var(--border)] overflow-hidden">
          <table className="w-full">
            <thead className="bg-[var(--hover-bg)] border-b border-[var(--border)]">
              <tr>
                <th className="px-6 py-3 text-left text-xs font-medium text-gray-400 uppercase">
                  Session ID
                </th>
                <th className="px-6 py-3 text-left text-xs font-medium text-gray-400 uppercase">
                  Target
                </th>
                <th className="px-6 py-3 text-left text-xs font-medium text-gray-400 uppercase">
                  OS
                </th>
                <th className="px-6 py-3 text-left text-xs font-medium text-gray-400 uppercase">
                  User
                </th>
                <th className="px-6 py-3 text-left text-xs font-medium text-gray-400 uppercase">
                  Privilege
                </th>
                <th className="px-6 py-3 text-left text-xs font-medium text-gray-400 uppercase">
                  State
                </th>
                <th className="px-6 py-3 text-left text-xs font-medium text-gray-400 uppercase">
                  Last Activity
                </th>
                <th className="px-6 py-3 text-left text-xs font-medium text-gray-400 uppercase">
                  Actions
                </th>
              </tr>
            </thead>
            <tbody className="divide-y divide-[var(--border)]">
              {sessions?.map((session) => (
                <tr
                  key={session.id}
                  className="hover:bg-[var(--hover-bg)] transition-colors cursor-pointer"
                  onClick={() => setSelectedSession(session.id)}
                >
                  <td className="px-6 py-4 text-sm font-mono text-gray-400">
                    {session.id.substring(0, 8)}...
                  </td>
                  <td className="px-6 py-4 text-sm font-mono">
                    {session.host_info.ip_address || session.remote_addr}
                  </td>
                  <td className="px-6 py-4 text-sm">
                    {session.host_info.os_type}
                  </td>
                  <td className="px-6 py-4 text-sm text-gray-400">
                    {session.username || "unknown"}
                  </td>
                  <td className="px-6 py-4 text-sm">
                    <span className={getPrivilegeColor(session.privilege)}>
                      {session.privilege}
                    </span>
                  </td>
                  <td className="px-6 py-4 text-sm">
                    <span className={getStateColor(session.state)}>
                      {session.state}
                    </span>
                  </td>
                  <td className="px-6 py-4 text-sm text-gray-400">
                    {formatRelativeTime(session.last_activity)}
                  </td>
                  <td className="px-6 py-4 text-sm">
                    <button
                      onClick={(e) => {
                        e.stopPropagation();
                        setSelectedSession(session.id);
                      }}
                      className="p-2 hover:bg-primary/10 text-primary rounded transition-colors"
                      title="Open workspace"
                    >
                      <ChevronRight size={16} />
                    </button>
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      )}
    </div>
  );
}
