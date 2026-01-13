"use client";

import { SessionMetadata, apiClient } from "@/lib/api-client";
import { useState, useRef, useEffect } from "react";
import { useMutation } from "@tanstack/react-query";
import {
  ArrowLeft,
  Send,
  Upload,
  Download,
  Minimize2,
  FileText,
  Terminal as TerminalIcon,
} from "lucide-react";
import { formatTimestamp, getPrivilegeColor, getStateColor } from "@/lib/utils";

interface SessionWorkspaceProps {
  session: SessionMetadata;
  onClose: () => void;
}

export function SessionWorkspace({ session, onClose }: SessionWorkspaceProps) {
  const [command, setCommand] = useState("");
  const [output, setOutput] = useState<string[]>([]);
  const outputRef = useRef<HTMLDivElement>(null);

  const sendCommandMutation = useMutation({
    mutationFn: (cmd: string) => apiClient.sendCommand(session.id, cmd),
    onSuccess: () => {
      setCommand("");
    },
  });

  const backgroundMutation = useMutation({
    mutationFn: () => apiClient.backgroundSession(session.id),
    onSuccess: () => {
      onClose();
    },
  });

  useEffect(() => {
    // Subscribe to events for this session
    const unsubscribe = apiClient.onEvent((event) => {
      if (
        event.event.type === "CommandOutput" &&
        event.event.data.session_id === session.id
      ) {
        setOutput((prev) => [...prev, event.event.data.output]);
      }
    });

    return unsubscribe;
  }, [session.id]);

  useEffect(() => {
    // Auto-scroll to bottom
    if (outputRef.current) {
      outputRef.current.scrollTop = outputRef.current.scrollHeight;
    }
  }, [output]);

  const handleSubmit = (e: React.FormEvent) => {
    e.preventDefault();
    if (command.trim()) {
      setOutput((prev) => [...prev, `$ ${command}`]);
      sendCommandMutation.mutate(command);
    }
  };

  const quickActions = [
    { label: "whoami", command: "whoami" },
    { label: "pwd", command: "pwd" },
    { label: "uname -a", command: "uname -a" },
    { label: "ifconfig", command: "ifconfig" },
    { label: "ps aux", command: "ps aux" },
  ];

  return (
    <div className="flex flex-col h-screen">
      {/* Header */}
      <div className="bg-[var(--sidebar-bg)] border-b border-[var(--border)] p-4">
        <div className="flex items-center justify-between">
          <div className="flex items-center gap-4">
            <button
              onClick={onClose}
              className="p-2 hover:bg-[var(--hover-bg)] rounded transition-colors"
            >
              <ArrowLeft size={20} />
            </button>
            <div>
              <div className="flex items-center gap-3">
                <TerminalIcon size={20} className="text-primary" />
                <h2 className="text-lg font-semibold">
                  Session: {session.id.substring(0, 8)}
                </h2>
                <span className={getStateColor(session.state)}>
                  {session.state}
                </span>
              </div>
              <div className="text-sm text-gray-400 mt-1">
                <span className="font-mono">
                  {session.username || "unknown"}@
                  {session.host_info.hostname || session.host_info.ip_address}
                </span>
                <span className="mx-2">•</span>
                <span>{session.host_info.os_type}</span>
                <span className="mx-2">•</span>
                <span className={getPrivilegeColor(session.privilege)}>
                  {session.privilege}
                </span>
              </div>
            </div>
          </div>

          <div className="flex items-center gap-2">
            <button
              onClick={() => backgroundMutation.mutate()}
              className="flex items-center gap-2 px-3 py-2 bg-[var(--hover-bg)] hover:bg-[var(--border)] rounded transition-colors text-sm"
            >
              <Minimize2 size={16} />
              Background
            </button>
          </div>
        </div>
      </div>

      {/* Main Content */}
      <div className="flex-1 grid grid-cols-2 gap-4 p-4 overflow-hidden">
        {/* Left: Terminal Output */}
        <div className="flex flex-col bg-[var(--card-bg)] rounded-lg border border-[var(--border)] overflow-hidden">
          <div className="p-3 border-b border-[var(--border)] flex items-center justify-between">
            <span className="text-sm font-medium">Terminal Output</span>
            <button
              onClick={() => setOutput([])}
              className="text-xs text-gray-500 hover:text-gray-300"
            >
              Clear
            </button>
          </div>

          <div
            ref={outputRef}
            className="flex-1 p-4 font-mono text-sm overflow-y-auto bg-black/20"
          >
            {output.length === 0 ? (
              <div className="text-gray-600">
                No output yet. Start sending commands below.
              </div>
            ) : (
              output.map((line, i) => (
                <div key={i} className="whitespace-pre-wrap break-words">
                  {line}
                </div>
              ))
            )}
          </div>

          {/* Command Input */}
          <form
            onSubmit={handleSubmit}
            className="p-3 border-t border-[var(--border)] flex items-center gap-2"
          >
            <input
              type="text"
              value={command}
              onChange={(e) => setCommand(e.target.value)}
              placeholder="Enter command..."
              className="flex-1 px-3 py-2 bg-[var(--background)] border border-[var(--border)] rounded focus:outline-none focus:ring-2 focus:ring-primary font-mono text-sm"
            />
            <button
              type="submit"
              disabled={sendCommandMutation.isPending || !command.trim()}
              className="p-2 bg-primary hover:bg-primary-hover rounded transition-colors disabled:opacity-50"
            >
              <Send size={18} />
            </button>
          </form>
        </div>

        {/* Right: Controls & Info */}
        <div className="flex flex-col gap-4 overflow-y-auto">
          {/* Session Info */}
          <div className="bg-[var(--card-bg)] rounded-lg border border-[var(--border)] p-4">
            <h3 className="font-semibold mb-3">Session Information</h3>
            <div className="space-y-2 text-sm">
              <InfoRow label="Session ID" value={session.id} mono />
              <InfoRow
                label="Remote Address"
                value={session.remote_addr}
                mono
              />
              <InfoRow
                label="Created"
                value={formatTimestamp(session.created_at)}
              />
              <InfoRow
                label="Last Activity"
                value={formatTimestamp(session.last_activity)}
              />
              <InfoRow label="Transport" value={session.transport} />
              <InfoRow label="Shell" value={session.shell_type} />
              <InfoRow
                label="Directory"
                value={session.current_directory || "unknown"}
                mono
              />
            </div>
          </div>

          {/* Quick Actions */}
          <div className="bg-[var(--card-bg)] rounded-lg border border-[var(--border)] p-4">
            <h3 className="font-semibold mb-3">Quick Actions</h3>
            <div className="grid grid-cols-2 gap-2">
              {quickActions.map((action) => (
                <button
                  key={action.command}
                  onClick={() => {
                    setOutput((prev) => [...prev, `$ ${action.command}`]);
                    sendCommandMutation.mutate(action.command);
                  }}
                  className="px-3 py-2 bg-[var(--hover-bg)] hover:bg-[var(--border)] rounded text-sm transition-colors text-left"
                >
                  {action.label}
                </button>
              ))}
            </div>
          </div>

          {/* File Operations */}
          <div className="bg-[var(--card-bg)] rounded-lg border border-[var(--border)] p-4">
            <h3 className="font-semibold mb-3">File Operations</h3>
            <div className="space-y-2">
              <button className="w-full flex items-center gap-2 px-3 py-2 bg-[var(--hover-bg)] hover:bg-[var(--border)] rounded text-sm transition-colors">
                <Upload size={16} />
                Upload File
              </button>
              <button className="w-full flex items-center gap-2 px-3 py-2 bg-[var(--hover-bg)] hover:bg-[var(--border)] rounded text-sm transition-colors">
                <Download size={16} />
                Download File
              </button>
              <button className="w-full flex items-center gap-2 px-3 py-2 bg-[var(--hover-bg)] hover:bg-[var(--border)] rounded text-sm transition-colors">
                <FileText size={16} />
                Deploy Tool
              </button>
            </div>
          </div>
        </div>
      </div>
    </div>
  );
}

function InfoRow({
  label,
  value,
  mono,
}: {
  label: string;
  value: string;
  mono?: boolean;
}) {
  return (
    <div className="flex items-center justify-between">
      <span className="text-gray-500">{label}:</span>
      <span className={mono ? "font-mono text-xs" : ""}>{value}</span>
    </div>
  );
}
