"use client";

import { useQuery, useMutation, useQueryClient } from "@tanstack/react-query";
import { apiClient } from "@/lib/api-client";
import { useState } from "react";
import { Play, Square, Plus, Radio } from "lucide-react";
import { formatTimestamp, getStateColor } from "@/lib/utils";

export function Listeners() {
  const [showCreateModal, setShowCreateModal] = useState(false);
  const queryClient = useQueryClient();

  const { data: listeners, isLoading } = useQuery({
    queryKey: ["listeners"],
    queryFn: () => apiClient.listListeners(),
    refetchInterval: 3000,
  });

  const startMutation = useMutation({
    mutationFn: (id: string) => apiClient.startListener(id),
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: ["listeners"] });
    },
  });

  const stopMutation = useMutation({
    mutationFn: (id: string) => apiClient.stopListener(id),
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: ["listeners"] });
    },
  });

  return (
    <div className="p-8 space-y-6">
      <div className="flex items-center justify-between">
        <div>
          <h1 className="text-3xl font-bold">Listeners</h1>
          <p className="text-gray-500 mt-1">
            Manage listeners for incoming connections
          </p>
        </div>
        <button
          onClick={() => setShowCreateModal(true)}
          className="flex items-center gap-2 px-4 py-2 bg-primary hover:bg-primary-hover rounded-lg transition-colors"
        >
          <Plus size={18} />
          Create Listener
        </button>
      </div>

      {isLoading ? (
        <div className="flex items-center justify-center py-12">
          <div className="text-gray-500">Loading listeners...</div>
        </div>
      ) : listeners?.length === 0 ? (
        <div className="flex flex-col items-center justify-center py-12 text-center">
          <Radio size={48} className="text-gray-600 mb-4" />
          <p className="text-gray-500">No listeners configured</p>
          <button
            onClick={() => setShowCreateModal(true)}
            className="mt-4 px-4 py-2 bg-primary hover:bg-primary-hover rounded-lg transition-colors"
          >
            Create Your First Listener
          </button>
        </div>
      ) : (
        <div className="bg-[var(--card-bg)] rounded-lg border border-[var(--border)] overflow-hidden">
          <table className="w-full">
            <thead className="bg-[var(--hover-bg)] border-b border-[var(--border)]">
              <tr>
                <th className="px-6 py-3 text-left text-xs font-medium text-gray-400 uppercase">
                  Name
                </th>
                <th className="px-6 py-3 text-left text-xs font-medium text-gray-400 uppercase">
                  Type
                </th>
                <th className="px-6 py-3 text-left text-xs font-medium text-gray-400 uppercase">
                  Address
                </th>
                <th className="px-6 py-3 text-left text-xs font-medium text-gray-400 uppercase">
                  State
                </th>
                <th className="px-6 py-3 text-left text-xs font-medium text-gray-400 uppercase">
                  Connections
                </th>
                <th className="px-6 py-3 text-left text-xs font-medium text-gray-400 uppercase">
                  Actions
                </th>
              </tr>
            </thead>
            <tbody className="divide-y divide-[var(--border)]">
              {listeners?.map((listener) => (
                <tr
                  key={listener.config.id}
                  className="hover:bg-[var(--hover-bg)] transition-colors"
                >
                  <td className="px-6 py-4 text-sm font-medium">
                    {listener.config.name}
                  </td>
                  <td className="px-6 py-4 text-sm text-gray-400">
                    {listener.config.listener_type}
                  </td>
                  <td className="px-6 py-4 text-sm font-mono text-gray-400">
                    {listener.config.bind_address}:{listener.config.bind_port}
                  </td>
                  <td className="px-6 py-4 text-sm">
                    <span className={getStateColor(listener.state)}>
                      {listener.state}
                    </span>
                  </td>
                  <td className="px-6 py-4 text-sm text-gray-400">
                    {listener.connection_count}
                  </td>
                  <td className="px-6 py-4 text-sm">
                    <div className="flex items-center gap-2">
                      {listener.state === "Running" ? (
                        <button
                          onClick={() => stopMutation.mutate(listener.config.id)}
                          className="p-2 hover:bg-danger/10 text-danger rounded transition-colors"
                          title="Stop"
                        >
                          <Square size={16} />
                        </button>
                      ) : (
                        <button
                          onClick={() => startMutation.mutate(listener.config.id)}
                          className="p-2 hover:bg-success/10 text-success rounded transition-colors"
                          title="Start"
                        >
                          <Play size={16} />
                        </button>
                      )}
                    </div>
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      )}

      {showCreateModal && (
        <CreateListenerModal onClose={() => setShowCreateModal(false)} />
      )}
    </div>
  );
}

function CreateListenerModal({ onClose }: { onClose: () => void }) {
  const queryClient = useQueryClient();
  const [formData, setFormData] = useState({
    name: "",
    listener_type: "ReverseShell",
    bind_address: "0.0.0.0",
    bind_port: "4444",
    transport: "Tcp",
  });

  const createMutation = useMutation({
    mutationFn: (data: typeof formData) =>
      apiClient.createListener({
        ...data,
        bind_port: parseInt(data.bind_port),
      }),
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: ["listeners"] });
      onClose();
    },
  });

  const handleSubmit = (e: React.FormEvent) => {
    e.preventDefault();
    createMutation.mutate(formData);
  };

  return (
    <div className="fixed inset-0 bg-black/50 flex items-center justify-center z-50">
      <div className="bg-[var(--card-bg)] rounded-lg border border-[var(--border)] p-6 w-full max-w-md">
        <h2 className="text-xl font-bold mb-4">Create Listener</h2>

        <form onSubmit={handleSubmit} className="space-y-4">
          <div>
            <label className="block text-sm font-medium mb-2">Name</label>
            <input
              type="text"
              value={formData.name}
              onChange={(e) =>
                setFormData({ ...formData, name: e.target.value })
              }
              className="w-full px-3 py-2 bg-[var(--background)] border border-[var(--border)] rounded-lg focus:outline-none focus:ring-2 focus:ring-primary"
              required
            />
          </div>

          <div>
            <label className="block text-sm font-medium mb-2">Type</label>
            <select
              value={formData.listener_type}
              onChange={(e) =>
                setFormData({ ...formData, listener_type: e.target.value })
              }
              className="w-full px-3 py-2 bg-[var(--background)] border border-[var(--border)] rounded-lg focus:outline-none focus:ring-2 focus:ring-primary"
            >
              <option value="ReverseShell">Reverse Shell</option>
              <option value="BindShell">Bind Shell</option>
              <option value="HttpsReverse">HTTPS Reverse</option>
            </select>
          </div>

          <div>
            <label className="block text-sm font-medium mb-2">
              Bind Address
            </label>
            <input
              type="text"
              value={formData.bind_address}
              onChange={(e) =>
                setFormData({ ...formData, bind_address: e.target.value })
              }
              className="w-full px-3 py-2 bg-[var(--background)] border border-[var(--border)] rounded-lg focus:outline-none focus:ring-2 focus:ring-primary"
              required
            />
          </div>

          <div>
            <label className="block text-sm font-medium mb-2">Port</label>
            <input
              type="number"
              value={formData.bind_port}
              onChange={(e) =>
                setFormData({ ...formData, bind_port: e.target.value })
              }
              className="w-full px-3 py-2 bg-[var(--background)] border border-[var(--border)] rounded-lg focus:outline-none focus:ring-2 focus:ring-primary"
              required
            />
          </div>

          <div className="flex items-center gap-3 pt-4">
            <button
              type="submit"
              disabled={createMutation.isPending}
              className="flex-1 px-4 py-2 bg-primary hover:bg-primary-hover rounded-lg transition-colors disabled:opacity-50"
            >
              {createMutation.isPending ? "Creating..." : "Create"}
            </button>
            <button
              type="button"
              onClick={onClose}
              className="flex-1 px-4 py-2 bg-[var(--hover-bg)] hover:bg-[var(--border)] rounded-lg transition-colors"
            >
              Cancel
            </button>
          </div>

          {createMutation.isError && (
            <div className="text-danger text-sm">
              Failed to create listener. Please try again.
            </div>
          )}
        </form>
      </div>
    </div>
  );
}
