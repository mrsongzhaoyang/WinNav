import { create } from "zustand";
import type { AppData, Settings } from "../types";
import { api } from "../lib/tauri";

interface AppStore {
  data: AppData;
  settings: Settings;
  search: string;
  activeGroup: string;
  loading: boolean;
  toast: string | null;
  invalidIds: Set<string>;
  selectedId: string | null;
  showSettings: boolean;
  importPassword: string;
  exportPassword: string;

  init: () => Promise<void>;
  setSearch: (s: string) => void;
  setActiveGroup: (g: string) => void;
  setToast: (t: string | null) => void;
  setData: (d: AppData) => void;
  setSettings: (s: Settings) => void;
  setSelectedId: (id: string | null) => void;
  setShowSettings: (v: boolean) => void;
  refreshHealth: () => Promise<void>;
  persist: () => Promise<void>;
}

const defaultSettings: Settings = {
  theme: "dark",
  viewMode: "tile",
  sortMode: "manual",
  autostart: false,
  hotkey: "Ctrl+Shift+W",
  launcherHotkey: "Alt+Space",
  portable: false,
  profile: "default",
  widgetMode: false,
};

export const useAppStore = create<AppStore>((set, get) => ({
  data: { version: 3, app: "WinNav", groups: [], items: [], notes: [] },
  settings: defaultSettings,
  search: "",
  activeGroup: "all",
  loading: true,
  toast: null,
  invalidIds: new Set(),
  selectedId: null,
  showSettings: false,
  importPassword: "",
  exportPassword: "",

  init: async () => {
    try {
      const [data, rawSettings] = await Promise.all([
        api.loadData(),
        api.getSettings(),
      ]);
      const settings = mapSettings(rawSettings as Settings);
      set({ data, settings, loading: false });
      await get().refreshHealth();
    } catch (e) {
      set({ loading: false, toast: String(e) });
    }
  },

  setSearch: (s) => set({ search: s }),
  setActiveGroup: (g) => set({ activeGroup: g }),
  setToast: (t) => set({ toast: t }),
  setData: (d) => set({ data: d }),
  setSettings: (s) => set({ settings: s }),
  setSelectedId: (id) => set({ selectedId: id }),
  setShowSettings: (v) => set({ showSettings: v }),

  refreshHealth: async () => {
    try {
      const ids = await api.checkItemsHealth();
      set({ invalidIds: new Set(ids) });
      const data = await api.loadData();
      set({ data });
    } catch {
      /* ignore */
    }
  },

  persist: async () => {
    await api.saveData(get().data);
  },
}));

export function mapSettings(raw: Settings): Settings {
  const theme =
    raw.theme === "light" || raw.theme === "dark" ? raw.theme : "dark";
  return {
    ...raw,
    theme,
    viewMode: (raw as Settings & { view_mode?: string }).viewMode ??
      (raw as Settings & { view_mode?: string }).view_mode ??
      "tile",
    widgetMode:
      (raw as Settings & { widget_mode?: boolean }).widgetMode ??
      (raw as Settings & { widget_mode?: boolean }).widget_mode ??
      false,
  };
}
