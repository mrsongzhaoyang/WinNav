import { invoke } from "@tauri-apps/api/core";
import { convertFileSrc } from "@tauri-apps/api/core";
import type {
  AppData,
  BookmarkImportResult,
  Group,
  NavItem,
  Note,
  Settings,
  UsageStats,
} from "../types";

export const api = {
  loadData: () => invoke<AppData>("load_data"),
  saveData: (data: AppData) => invoke<void>("save_data_cmd", { data }),
  parseInput: (text: string) =>
    invoke<{
      type: "web" | "local" | "remote";
      title: string;
      url: string | null;
      path: string | null;
    }>("parse_input_cmd", { text }),
  addItem: (text: string, force?: boolean) =>
    invoke<NavItem>("add_item", { text, force }),
  openItem: (id: string, modifiers?: string) =>
    invoke<void>("open_item", { id, modifiers }),
  removeItem: (id: string) => invoke<void>("remove_item", { id }),
  updateItem: (id: string, title: string) =>
    invoke<NavItem>("update_item", { id, title }),
  clearAll: () => invoke<void>("clear_all"),
  exportData: (password?: string) =>
    invoke<string | null>("export_data", { password: password ?? null }),
  importData: (mode: string, password?: string) =>
    invoke<AppData>("import_data", { mode, password: password ?? null }),
  pathExists: (path: string) => invoke<boolean>("path_exists", { path }),
  copyItem: (id: string) => invoke<void>("copy_item", { id }),
  revealInExplorer: (id: string) =>
    invoke<void>("reveal_in_explorer_cmd", { id }),
  togglePin: (id: string) => invoke<NavItem>("toggle_pin", { id }),
  setItemGroup: (id: string, groupId: string | null) =>
    invoke<NavItem>("set_item_group", { id, groupId }),
  checkItemsHealth: () => invoke<string[]>("check_items_health"),
  fetchItemIcon: (id: string) => invoke<NavItem>("fetch_item_icon_cmd", { id }),
  setItemIcon: (id: string, icon: string) =>
    invoke<NavItem>("set_item_icon", { id, icon }),
  getSettings: () => invoke<Settings>("get_settings"),
  saveSettings: (settings: Settings) =>
    invoke<void>("save_settings_cmd", { settings }),
  listBackups: () =>
    invoke<{ filename: string; createdAt: string; size: number }[]>(
      "list_backups_cmd",
    ),
  restoreBackup: (filename: string) =>
    invoke<AppData>("restore_backup_cmd", { filename }),
  deleteBackup: (filename: string) =>
    invoke<void>("delete_backup_cmd", { filename }),
  switchProfile: (profile: string) =>
    invoke<AppData>("switch_profile", { profile }),
  addGroup: (name: string) => invoke<Group>("add_group", { name }),
  renameGroup: (id: string, name: string) =>
    invoke<Group>("rename_group", { id, name }),
  removeGroup: (id: string) => invoke<void>("remove_group", { id }),
  getIconPath: (icon: string) =>
    invoke<string | null>("get_icon_path", { icon }),
  getIconDisplay: (icon: string) =>
    invoke<string | null>("get_icon_display", { icon }),
  setOpenWith: (id: string, openWith: string) =>
    invoke<NavItem>("set_open_with", { id, openWith }),

  batchRemoveItems: (ids: string[]) =>
    invoke<number>("batch_remove_items", { ids }),
  batchSetGroup: (ids: string[], groupId: string | null) =>
    invoke<number>("batch_set_group", { ids, groupId }),
  batchSetIcon: (ids: string[], icon: string) =>
    invoke<number>("batch_set_icon", { ids, icon }),
  updateRemoteItem: (
    id: string,
    title?: string | null,
    username?: string | null,
    password?: string | null,
  ) =>
    invoke<NavItem>("update_remote_item", {
      id,
      title: title ?? null,
      username: username ?? null,
      password: password ?? null,
    }),
  importChromeBookmarks: (
    groupId?: string | null,
    useDefaultPath?: boolean,
  ) =>
    invoke<BookmarkImportResult>("import_chrome_bookmarks", {
      groupId: groupId ?? null,
      useDefaultPath: useDefaultPath ?? true,
    }),
  pickIconFile: (id: string) => invoke<NavItem>("pick_icon_file", { id }),
  importIconFromClipboard: (id: string) =>
    invoke<NavItem>("import_icon_from_clipboard_cmd", { id }),
  getUsageStats: () => invoke<UsageStats>("get_usage_stats"),
  saveNotes: (notes: Note[]) => invoke<void>("save_notes", { notes }),
  applyWidgetMode: (enabled: boolean) =>
    invoke<void>("apply_widget_mode", { enabled }),
};

export function iconSrc(path: string | null | undefined): string | null {
  if (!path) return null;
  if (path.endsWith(".emoji")) return null;
  try {
    return convertFileSrc(path);
  } catch {
    return null;
  }
}

export function filterItems(
  items: NavItem[],
  query: string,
  groupId: string | null,
): NavItem[] {
  let list = [...items];
  if (groupId && groupId !== "all") {
    list = list.filter((i) => i.groupId === groupId);
  }
  const q = query.trim().toLowerCase();
  if (!q) return list;
  return list.filter((i) => {
    const hay = [i.title, i.url ?? "", i.path ?? ""].join(" ").toLowerCase();
    return hay.includes(q);
  });
}
