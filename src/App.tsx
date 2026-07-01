import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { createPortal } from "react-dom";
import { listen } from "@tauri-apps/api/event";
import { setTheme as setAppTheme } from "@tauri-apps/api/app";
import { getCurrentWindow } from "@tauri-apps/api/window";

const TITLE_BAR_BG = "#0f1419";

/** 系统标题栏始终深色，与 WinNav 主界面一致 */
async function applyTitleBarTheme() {
  const win = getCurrentWindow();
  await Promise.all([
    setAppTheme("dark"),
    win.setTheme("dark"),
    win.setBackgroundColor(TITLE_BAR_BG),
  ]);
}
import { TagCard } from "./components/TagCard";
import { ContextMenu } from "./components/ContextMenu";
import { SettingsPanel } from "./components/SettingsPanel";
import { Sidebar } from "./components/Sidebar";
import { IconPicker } from "./components/IconPicker";
import { BatchBar } from "./components/BatchBar";
import { StatsPanel } from "./components/StatsPanel";
import { NotesPanel } from "./components/NotesPanel";
import { CalculatorModal } from "./components/CalculatorModal";
import { RemoteEditModal } from "./components/RemoteEditModal";
import { api, filterItems } from "./lib/tauri";
import { useAppStore } from "./store/useAppStore";
import type { AppPanel, Group, NavItem, ViewMode } from "./types";

export default function App() {
  const {
    data,
    settings,
    search,
    activeGroup,
    loading,
    toast,
    invalidIds,
    selectedId,
    showSettings,
    init,
    setSearch,
    setActiveGroup,
    setToast,
    setData,
    setSettings,
    setSelectedId,
    setShowSettings,
    refreshHealth,
  } = useAppStore();

  const [addText, setAddText] = useState("");
  const [menu, setMenu] = useState<{
    x: number;
    y: number;
    item: NavItem;
  } | null>(null);
  const [renameId, setRenameId] = useState<string | null>(null);
  const [renameVal, setRenameVal] = useState("");
  const [renameGroupId, setRenameGroupId] = useState<string | null>(null);
  const [renameGroupVal, setRenameGroupVal] = useState("");
  const [newGroupName, setNewGroupName] = useState("");
  const [iconPickerItem, setIconPickerItem] = useState<NavItem | null>(null);
  const [groupMenu, setGroupMenu] = useState<{
    x: number;
    y: number;
    group: Group;
  } | null>(null);
  const [activePanel, setActivePanel] = useState<AppPanel>("home");
  const [selectedIds, setSelectedIds] = useState<Set<string>>(new Set());
  const [batchIconIds, setBatchIconIds] = useState<string[] | null>(null);
  const [showCalc, setShowCalc] = useState(false);
  const [remoteEdit, setRemoteEdit] = useState<NavItem | null>(null);
  const [shortcutsExpanded, setShortcutsExpanded] = useState(false);
  const searchRef = useRef<HTMLInputElement>(null);

  const toggleSelect = (id: string) => {
    setSelectedIds((prev) => {
      const next = new Set(prev);
      if (next.has(id)) next.delete(id);
      else next.add(id);
      return next;
    });
  };

  const clearSelection = () => setSelectedIds(new Set());

  useEffect(() => {
    void init();
  }, [init]);

  useEffect(() => {
    const unlisten = listen("icon-updated", () => {
      void api.loadData().then(setData);
    });
    return () => {
      void unlisten.then((fn) => fn());
    };
  }, [setData]);

  useEffect(() => {
    document.documentElement.dataset.theme = settings.theme;
    void applyTitleBarTheme().catch(() => {});
  }, [settings.theme]);

  useEffect(() => {
    if (activePanel !== "home") setShortcutsExpanded(false);
  }, [activePanel]);

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.ctrlKey && e.key.toLowerCase() === "f") {
        e.preventDefault();
        searchRef.current?.focus();
      }
      if (e.key === "Escape") {
        if (shortcutsExpanded) {
          setShortcutsExpanded(false);
          return;
        }
        setSearch("");
        searchRef.current?.blur();
        setMenu(null);
        setGroupMenu(null);
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [setSearch, shortcutsExpanded]);

  const viewMode = (settings.viewMode ?? "tile") as ViewMode;

  const filtered = useMemo(
    () => filterItems(data.items, search, activeGroup),
    [data.items, search, activeGroup],
  );

  const matchCount = filtered.length;
  const totalCount = data.items.length;

  const activeGroupName =
    activePanel === "stats"
      ? "使用统计"
      : activePanel === "notes"
        ? "便签"
        : activeGroup === "all"
          ? "全部快捷方式"
          : data.groups.find((g) => g.id === activeGroup)?.name ?? "快捷方式";

  const setTheme = async (theme: string) => {
    const next = { ...settings, theme };
    await api.saveSettings(next);
    setSettings(next);
  };

  const showToast = (msg: string) => {
    setToast(msg);
    setTimeout(() => setToast(null), 2800);
  };

  const reload = () => api.loadData().then(setData);

  const handleAdd = async (force = false) => {
    const text = addText.trim();
    if (!text) return;
    try {
      const item = await api.addItem(text, force);
      await reload();
      setAddText("");
      showToast(`已添加：${item.title}（图标后台拉取中）`);
    } catch (e) {
      const msg = String(e);
      if (msg.includes("已存在") && !force) {
        if (confirm("该链接/路径已存在，是否仍要添加？")) {
          await handleAdd(true);
        }
      } else {
        showToast(msg);
      }
    }
  };

  const handleDrop = async (e: React.DragEvent) => {
    e.preventDefault();
    const text =
      e.dataTransfer.getData("text") ||
      e.dataTransfer.getData("text/plain") ||
      e.dataTransfer.getData("text/uri-list");
    if (text.trim()) {
      try {
        await api.addItem(text.trim());
        await reload();
        showToast("已通过拖放添加");
      } catch (err) {
        showToast(String(err));
      }
    }
  };

  const deleteGroup = async (g: Group) => {
    if (!confirm(`删除分组「${g.name}」？组内标签将变为未分组。`)) return;
    await api.removeGroup(g.id);
    if (activeGroup === g.id) setActiveGroup("all");
    await reload();
    showToast("已删除分组");
  };

  const openContext = (e: React.MouseEvent, item: NavItem) => {
    e.preventDefault();
    e.stopPropagation();
    setMenu({ x: e.clientX, y: e.clientY, item });
  };

  const menuItems = menu
    ? [
        { label: "打开", onClick: () => api.openItem(menu.item.id) },
        {
          label:
            menu.item.type === "remote"
              ? "复制连接地址"
              : "复制链接/路径",
          onClick: () =>
            api.copyItem(menu.item.id).then(() => showToast("已复制到剪贴板")),
        },
        ...(menu.item.type !== "remote"
          ? [
              {
                label: "刷新图标",
                onClick: () =>
                  api
                    .fetchItemIcon(menu.item.id)
                    .then(reload)
                    .then(() => showToast("图标已更新")),
              },
            ]
          : []),
        {
          label: menu.item.pinned ? "取消置顶" : "置顶",
          onClick: () => api.togglePin(menu.item.id).then(reload),
        },
        {
          label: "重命名",
          onClick: () => {
            setRenameId(menu.item.id);
            setRenameVal(menu.item.title);
          },
        },
        {
          label: "移动到",
          children: [
            ...data.groups.map((g) => ({
              label: g.name,
              onClick: () =>
                api.setItemGroup(menu.item.id, g.id).then(reload),
            })),
            {
              label: "未分组",
              onClick: () =>
                api.setItemGroup(menu.item.id, null).then(reload),
            },
          ],
        },
        ...(menu.item.type === "local"
          ? [
              {
                label: "在资源管理器中显示",
                onClick: () => api.revealInExplorer(menu.item.id),
              },
            ]
          : []),
        ...(menu.item.type === "remote"
          ? [
              {
                label: "编辑 RDP 凭据…",
                onClick: () => {
                  setRemoteEdit(menu.item);
                  setMenu(null);
                },
              },
            ]
          : []),
        {
          label: "加入批量选择",
          onClick: () => {
            toggleSelect(menu.item.id);
            setMenu(null);
          },
        },
        {
          label: "从图标库选择…",
          onClick: () => {
            setIconPickerItem(menu.item);
            setMenu(null);
          },
        },
        {
          label: "本地图片图标…",
          onClick: () =>
            api
              .pickIconFile(menu.item.id)
              .then(reload)
              .then(() => showToast("图标已更新")),
        },
        {
          label: "剪贴板截图图标",
          onClick: () =>
            api
              .importIconFromClipboard(menu.item.id)
              .then(reload)
              .then(() => showToast("已从剪贴板设置图标")),
        },
        {
          label: "删除",
          danger: true,
          onClick: () =>
            api.removeItem(menu.item.id).then(reload),
        },
      ]
    : [];

  const onKeyNav = useCallback(
    (e: KeyboardEvent) => {
      if (filtered.length === 0) return;
      const idx = filtered.findIndex((i) => i.id === selectedId);
      if (e.key === "ArrowRight" || e.key === "ArrowDown") {
        setSelectedId(filtered[(idx + 1) % filtered.length]?.id ?? null);
      }
      if (e.key === "ArrowLeft" || e.key === "ArrowUp") {
        setSelectedId(
          filtered[(idx - 1 + filtered.length) % filtered.length]?.id ?? null,
        );
      }
      if (e.key === "Enter" && selectedId) void api.openItem(selectedId);
      if (e.key === "Delete") {
        if (selectedIds.size > 0) {
          void api
            .batchRemoveItems([...selectedIds])
            .then(reload)
            .then(clearSelection);
        } else if (selectedId) {
          void api.removeItem(selectedId).then(reload);
        }
      }
    },
    [filtered, selectedId, selectedIds, setSelectedId, reload, clearSelection],
  );

  useEffect(() => {
    window.addEventListener("keydown", onKeyNav);
    return () => window.removeEventListener("keydown", onKeyNav);
  }, [onKeyNav]);

  if (loading) {
    return (
      <div className="app loading">
        <div className="loader">WinNav</div>
      </div>
    );
  }

  return (
    <div
      className={`app shell${shortcutsExpanded ? " shortcuts-expanded-mode" : ""}`}
      onDrop={handleDrop}
      onDragOver={(e) => e.preventDefault()}
    >
      <Sidebar
        activeGroup={activeGroup}
        activePanel={activePanel}
        groups={data.groups}
        settings={settings}
        newGroupName={newGroupName}
        onSelectGroup={setActiveGroup}
        onSelectPanel={setActivePanel}
        onNewGroupName={setNewGroupName}
        onAddGroup={() => {
          if (!newGroupName.trim()) return;
          void api
            .addGroup(newGroupName.trim())
            .then(reload)
            .then(() => setNewGroupName(""));
        }}
        onGroupContextMenu={(e, g) => {
          setGroupMenu({ x: e.clientX, y: e.clientY, group: g });
        }}
        onOpenSettings={() => setShowSettings(true)}
        onThemeChange={(t) => void setTheme(t)}
        onOpenCalculator={() => setShowCalc(true)}
      />

      <div className="main-panel">
        {!(shortcutsExpanded && activePanel === "home") && (
          <header className="page-header">
            <h1>{activeGroupName}</h1>
            <p className="page-desc">
              {search.trim()
                ? `搜索「${search.trim()}」— 匹配 ${matchCount} / 共 ${totalCount} 个`
                : `管理并快速打开本组的 ${totalCount} 个站点与本地路径`}
            </p>
          </header>
        )}

        {activePanel === "home" && (
          <>
            {!shortcutsExpanded && (
            <section className="panel-card toolbar-card">
              <div className="toolbar-row">
                <div className="search-field">
                  <span className="field-icon" aria-hidden>
                    ⌕
                  </span>
                  <input
                    ref={searchRef}
                    className="search-input"
                    placeholder="搜索标题、域名或路径…"
                    value={search}
                    onChange={(e) => setSearch(e.target.value)}
                  />
                </div>
              </div>
              <BatchBar
                count={selectedIds.size}
                groups={data.groups}
                onClear={clearSelection}
                onDelete={() => {
                  if (!confirm(`删除选中的 ${selectedIds.size} 项？`)) return;
                  void api
                    .batchRemoveItems([...selectedIds])
                    .then(reload)
                    .then(clearSelection)
                    .then(() => showToast("已批量删除"));
                }}
                onMove={(gid) => {
                  void api
                    .batchSetGroup([...selectedIds], gid)
                    .then(reload)
                    .then(() => showToast("已批量移动"));
                }}
                onSetIcon={() => setBatchIconIds([...selectedIds])}
              />
              <div className="toolbar-row add-row">
                <input
                  className="add-input"
                  placeholder="URL、本地路径或远程 114.132.165.27:3389 / rdp://..."
                  value={addText}
                  onChange={(e) => setAddText(e.target.value)}
                  onKeyDown={(e) => {
                    if (e.key === "Enter") void handleAdd();
                    if (e.key === "Escape") setAddText("");
                  }}
                />
                <button type="button" className="btn-primary" onClick={() => void handleAdd()}>
                  添加
                </button>
              </div>
              <p className="toolbar-tip">Ctrl+点击卡片可多选；批量改图标、移动或删除</p>
            </section>
            )}

            <section
              className={`panel-card shortcuts-card${shortcutsExpanded ? " is-expanded" : ""}`}
            >
              <div className="card-head">
                <h2>
                  {shortcutsExpanded ? activeGroupName : "快捷方式"}
                </h2>
                <div className="card-head-actions">
                  <button
                    type="button"
                    className="btn-expand-shortcuts"
                    title={
                      shortcutsExpanded
                        ? "退出全屏 (Esc)"
                        : "全屏展示本页快捷方式"
                    }
                    aria-label={
                      shortcutsExpanded ? "退出全屏" : "放大快捷方式"
                    }
                    onClick={() => setShortcutsExpanded((v) => !v)}
                  >
                    {shortcutsExpanded ? "⊟" : "⛶"}
                  </button>
                  <span className="count-badge">{matchCount} 项</span>
                </div>
              </div>
              <div className={`tag-grid view-${viewMode}`}>
                {filtered.length === 0 ? (
                  <div className="empty-state">
                    <p>
                      {search.trim()
                        ? "没有匹配项，请换个关键词"
                        : "暂无快捷方式，在上方输入链接或路径添加"}
                    </p>
                    {!search.trim() && data.items.length === 0 && (
                      <div className="templates">
                        <button
                          type="button"
                          className="btn-outline"
                          onClick={() => {
                            setAddText("https://www.doubao.com");
                            void handleAdd();
                          }}
                        >
                          + 豆包
                        </button>
                        <button
                          type="button"
                          className="btn-outline"
                          onClick={() => {
                            setAddText("https://chat.deepseek.com");
                            void handleAdd();
                          }}
                        >
                          + DeepSeek
                        </button>
                      </div>
                    )}
                  </div>
                ) : (
                  filtered.map((item) => (
                    <TagCard
                      key={item.id}
                      item={item}
                      viewMode={viewMode}
                      selected={selectedId === item.id}
                      checked={selectedIds.has(item.id)}
                      invalid={invalidIds.has(item.id) || !!item.invalid}
                      onOpen={() => api.openItem(item.id)}
                      onToggleCheck={() => toggleSelect(item.id)}
                      onContextMenu={(e) => openContext(e, item)}
                    />
                  ))
                )}
              </div>
            </section>
          </>
        )}

        {activePanel === "stats" && (
          <section className="panel-card">
            <StatsPanel />
          </section>
        )}

        {activePanel === "notes" && (
          <section className="panel-card notes-card">
            <NotesPanel
              notes={data.notes ?? []}
              onSave={async (notes) => {
                await api.saveNotes(notes);
                setData({ ...data, notes });
                showToast("便签已保存");
              }}
            />
          </section>
        )}
      </div>

      {toast && <div className="toast">{toast}</div>}

      {menu && (
        <ContextMenu
          x={menu.x}
          y={menu.y}
          items={menuItems}
          onClose={() => setMenu(null)}
        />
      )}

      {groupMenu && (
        <ContextMenu
          x={groupMenu.x}
          y={groupMenu.y}
          items={[
            {
              label: "重命名",
              onClick: () => {
                setRenameGroupId(groupMenu.group.id);
                setRenameGroupVal(groupMenu.group.name);
                setGroupMenu(null);
              },
            },
            {
              label: "删除此分组",
              danger: true,
              onClick: () => {
                if (
                  confirm(
                    `删除分组「${groupMenu.group.name}」？组内快捷方式将变为未分组。`,
                  )
                ) {
                  void deleteGroup(groupMenu.group);
                }
              },
            },
          ]}
          onClose={() => setGroupMenu(null)}
        />
      )}

      {renameGroupId &&
        createPortal(
          <div className="modal-overlay" onClick={() => setRenameGroupId(null)}>
            <div className="modal" onClick={(e) => e.stopPropagation()}>
              <h3>重命名分组</h3>
              <input
                value={renameGroupVal}
                onChange={(e) => setRenameGroupVal(e.target.value)}
                onKeyDown={(e) => {
                  if (e.key === "Enter" && renameGroupVal.trim()) {
                    void api
                      .renameGroup(renameGroupId, renameGroupVal.trim())
                      .then(reload)
                      .then(() => {
                        setRenameGroupId(null);
                        showToast("分组已重命名");
                      })
                      .catch((e) => showToast(String(e)));
                  }
                }}
                autoFocus
                maxLength={32}
              />
              <div className="modal-actions">
                <button type="button" onClick={() => setRenameGroupId(null)}>
                  取消
                </button>
                <button
                  type="button"
                  className="btn-primary"
                  disabled={!renameGroupVal.trim()}
                  onClick={() => {
                    void api
                      .renameGroup(renameGroupId, renameGroupVal.trim())
                      .then(reload)
                      .then(() => {
                        setRenameGroupId(null);
                        showToast("分组已重命名");
                      })
                      .catch((e) => showToast(String(e)));
                  }}
                >
                  确定
                </button>
              </div>
            </div>
          </div>,
          document.body,
        )}

      {renameId &&
        createPortal(
          <div className="modal-overlay" onClick={() => setRenameId(null)}>
            <div className="modal" onClick={(e) => e.stopPropagation()}>
              <h3>重命名</h3>
              <input
                value={renameVal}
                onChange={(e) => setRenameVal(e.target.value)}
                onKeyDown={(e) => {
                  if (e.key === "Enter") {
                    api
                      .updateItem(renameId, renameVal)
                      .then(reload)
                      .then(() => setRenameId(null));
                  }
                }}
                autoFocus
              />
              <div className="modal-actions">
                <button type="button" onClick={() => setRenameId(null)}>
                  取消
                </button>
              </div>
            </div>
          </div>,
          document.body,
        )}

      {(iconPickerItem || batchIconIds) && (
        <IconPicker
          itemTitle={
            batchIconIds
              ? `已选 ${batchIconIds.length} 项`
              : (iconPickerItem?.title ?? "")
          }
          itemId={iconPickerItem?.id ?? batchIconIds?.[0] ?? ""}
          onClose={() => {
            setIconPickerItem(null);
            setBatchIconIds(null);
          }}
          onPick={async (spec) => {
            const payload = spec.startsWith("emoji:")
              ? spec
              : `iconify:${spec}`;
            if (batchIconIds?.length) {
              await api.batchSetIcon(batchIconIds, payload);
              clearSelection();
            } else if (iconPickerItem) {
              await api.setItemIcon(iconPickerItem.id, payload);
            }
            await reload();
            showToast("图标已更新");
          }}
          onPickLocalFile={async (id) => {
            if (batchIconIds?.length) {
              showToast("批量请使用图标库或 emoji");
              return;
            }
            await api.pickIconFile(id);
            await reload();
            showToast("图标已更新");
          }}
          onPickClipboard={async (id) => {
            if (batchIconIds?.length) {
              showToast("批量请使用图标库或 emoji");
              return;
            }
            await api.importIconFromClipboard(id);
            await reload();
            showToast("已从剪贴板设置图标");
          }}
        />
      )}

      {remoteEdit && (
        <RemoteEditModal
          item={remoteEdit}
          onClose={() => setRemoteEdit(null)}
          onSave={async (title, username, password) => {
            await api.updateRemoteItem(
              remoteEdit.id,
              title,
              username,
              password,
            );
            await reload();
            setRemoteEdit(null);
            showToast("远程凭据已保存");
          }}
        />
      )}

      {showCalc && <CalculatorModal onClose={() => setShowCalc(false)} />}

      {showSettings && (
        <SettingsPanel
          settings={settings}
          groups={data.groups}
          onClose={() => setShowSettings(false)}
          onSave={async (s) => {
            await api.saveSettings(s);
            setSettings(s);
            if (s.profile !== settings.profile) {
              setData(await api.switchProfile(s.profile));
            }
            setShowSettings(false);
            showToast("设置已保存");
            await refreshHealth();
          }}
          onDataChange={setData}
          onToast={showToast}
        />
      )}
    </div>
  );
}
