import { clsx, type ClassValue } from "clsx";
import { twMerge } from "tailwind-merge";

export function cn(...inputs: ClassValue[]) {
  return twMerge(clsx(inputs));
}

export function formatTimestamp(timestamp: string): string {
  return new Date(timestamp).toLocaleString();
}

export function formatRelativeTime(timestamp: string): string {
  const now = new Date();
  const then = new Date(timestamp);
  const diff = now.getTime() - then.getTime();

  const seconds = Math.floor(diff / 1000);
  const minutes = Math.floor(seconds / 60);
  const hours = Math.floor(minutes / 60);
  const days = Math.floor(hours / 24);

  if (days > 0) return `${days}d ago`;
  if (hours > 0) return `${hours}h ago`;
  if (minutes > 0) return `${minutes}m ago`;
  return `${seconds}s ago`;
}

export function getPrivilegeColor(privilege: string): string {
  switch (privilege.toLowerCase()) {
    case "root":
    case "system":
    case "administrator":
      return "text-danger";
    case "user":
      return "text-warning";
    default:
      return "text-gray-400";
  }
}

export function getStateColor(state: string): string {
  switch (state.toLowerCase()) {
    case "active":
    case "running":
      return "text-success";
    case "background":
      return "text-warning";
    case "stopped":
    case "disconnected":
      return "text-gray-500";
    case "error":
      return "text-danger";
    default:
      return "text-gray-400";
  }
}
