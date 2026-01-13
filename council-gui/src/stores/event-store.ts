import { create } from "zustand";
import { EventEnvelope } from "@/lib/api-client";

interface EventStore {
  events: EventEnvelope[];
  addEvent: (event: EventEnvelope) => void;
  clearEvents: () => void;
}

export const useEventStore = create<EventStore>((set) => ({
  events: [],
  addEvent: (event) =>
    set((state) => ({
      events: [event, ...state.events].slice(0, 1000), // Keep last 1000 events
    })),
  clearEvents: () => set({ events: [] }),
}));
