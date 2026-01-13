"use client";

import { Settings as SettingsIcon } from "lucide-react";

export function Settings() {
  return (
    <div className="p-8 space-y-6">
      <div>
        <h1 className="text-3xl font-bold">Settings</h1>
        <p className="text-gray-500 mt-1">
          Configure Council application settings
        </p>
      </div>

      <div className="bg-[var(--card-bg)] rounded-lg border border-[var(--border)] p-6 max-w-2xl">
        <h3 className="font-semibold mb-4">General Settings</h3>

        <div className="space-y-4">
          <div>
            <label className="block text-sm font-medium mb-2">
              API Server Address
            </label>
            <input
              type="text"
              defaultValue="http://127.0.0.1:50051"
              className="w-full px-3 py-2 bg-[var(--background)] border border-[var(--border)] rounded-lg focus:outline-none focus:ring-2 focus:ring-primary font-mono"
            />
          </div>

          <div>
            <label className="block text-sm font-medium mb-2">Theme</label>
            <select className="w-full px-3 py-2 bg-[var(--background)] border border-[var(--border)] rounded-lg focus:outline-none focus:ring-2 focus:ring-primary">
              <option value="dark">Dark (Default)</option>
              <option value="light" disabled>
                Light (Coming Soon)
              </option>
            </select>
          </div>

          <div className="pt-4">
            <button className="px-4 py-2 bg-primary hover:bg-primary-hover rounded-lg transition-colors">
              Save Settings
            </button>
          </div>
        </div>
      </div>
    </div>
  );
}
