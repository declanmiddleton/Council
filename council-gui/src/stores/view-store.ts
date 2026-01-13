import { create } from "zustand";

export type ViewType =
  | "dashboard"
  | "listeners"
  | "sessions"
  | "payloads"
  | "tools"
  | "logs"
  | "settings";

interface ViewStore {
  currentView: ViewType;
  setView: (view: ViewType) => void;
  selectedSessionId: string | null;
  setSelectedSession: (id: string | null) => void;
}

export const useViewStore = create<ViewStore>((set) => ({
  currentView: "dashboard",
  setView: (view) => set({ currentView: view }),
  selectedSessionId: null,
  setSelectedSession: (id) => set({ selectedSessionId: id }),
}));
