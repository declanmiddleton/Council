"use client";

import { Wrench } from "lucide-react";

export function Tools() {
  return (
    <div className="p-8 space-y-6">
      <div>
        <h1 className="text-3xl font-bold">Tools</h1>
        <p className="text-gray-500 mt-1">
          Manage and deploy tools to sessions
        </p>
      </div>

      <div className="flex flex-col items-center justify-center py-12 text-center">
        <Wrench size={48} className="text-gray-600 mb-4" />
        <p className="text-gray-500">No tools configured</p>
        <p className="text-sm text-gray-600 mt-2">
          Tools like linpeas.sh, winPEAS, etc. will be managed here
        </p>
      </div>
    </div>
  );
}
