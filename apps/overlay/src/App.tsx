import { getCurrentWindow } from "@tauri-apps/api/window";
import { SettingsApp } from "./SettingsApp";
import { ToastApp } from "./ToastApp";

function isSettingsWindow(): boolean {
  if (typeof window === "undefined") return false;
  if ("__TAURI_INTERNALS__" in window) {
    try {
      return getCurrentWindow().label === "settings";
    } catch {
      return false;
    }
  }
  return new URLSearchParams(window.location.search).get("view") === "settings";
}

export function App() {
  return isSettingsWindow() ? <SettingsApp /> : <ToastApp />;
}
