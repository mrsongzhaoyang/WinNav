export type ItemType = "web" | "local" | "remote";

export interface OpenDayStat {
  date: string;
  count: number;
}

export interface NavItem {
  id: string;
  type: ItemType;
  title: string;
  url: string | null;
  path: string | null;
  order: number;
  pinned?: boolean;
  groupId?: string | null;
  icon?: string | null;
  openWith?: string;
  lastOpenedAt?: string | null;
  openCount?: number;
  openHistory?: OpenDayStat[];
  rdpUsername?: string | null;
  rdpPasswordEnc?: string | null;
  createdAt: string;
  updatedAt: string;
  invalid?: boolean;
}

export interface Group {
  id: string;
  name: string;
  order: number;
  collapsed?: boolean;
}

export interface Note {
  id: string;
  title: string;
  content: string;
  createdAt: string;
  updatedAt: string;
}

export interface AppData {
  version: number;
  app: string;
  profile?: string;
  groups: Group[];
  items: NavItem[];
  notes?: Note[];
}

export interface Settings {
  theme: string;
  viewMode: string;
  sortMode: string;
  autostart: boolean;
  hotkey: string;
  launcherHotkey: string;
  backupDir?: string | null;
  portable: boolean;
  profile: string;
  widgetMode?: boolean;
}

export type ViewMode = "tile" | "compact" | "list" | "comfortable";

export type AppPanel = "home" | "stats" | "notes";

export interface UsageItemBrief {
  id: string;
  title: string;
  itemType: ItemType;
  openCount: number;
  lastOpenedAt?: string | null;
}

export interface HeatmapDay {
  date: string;
  count: number;
}

export interface UsageStats {
  totalOpens: number;
  topItems: UsageItemBrief[];
  unusedItems: UsageItemBrief[];
  heatmap: HeatmapDay[];
}

export interface BookmarkImportResult {
  added: number;
  skipped: number;
  groupId?: string | null;
}
