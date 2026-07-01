import { useState } from "react";
import type { AppPanel, Group, Settings } from "../types";

type SidebarTab = "groups" | "views";

interface Props {
  activeGroup: string;
  activePanel: AppPanel;
  groups: Group[];
  settings: Settings;
  newGroupName: string;
  onSelectGroup: (id: string) => void;
  onSelectPanel: (panel: AppPanel) => void;
  onNewGroupName: (v: string) => void;
  onAddGroup: () => void;
  onGroupContextMenu: (e: React.MouseEvent, g: Group) => void;
  onOpenSettings: () => void;
  onThemeChange: (theme: string) => void;
  onOpenCalculator: () => void;
}

export function Sidebar({
  activeGroup,
  activePanel,
  groups,
  settings,
  newGroupName,
  onSelectGroup,
  onSelectPanel,
  onNewGroupName,
  onAddGroup,
  onGroupContextMenu,
  onOpenSettings,
  onThemeChange,
  onOpenCalculator,
}: Props) {
  const [sidebarTab, setSidebarTab] = useState<SidebarTab>("groups");

  const selectGroup = (groupId: string) => {
    setSidebarTab("groups");
    onSelectPanel("home");
    onSelectGroup(groupId);
  };

  const selectView = (panel: AppPanel) => {
    setSidebarTab("views");
    onSelectPanel(panel);
  };

  const openCalculator = () => {
    setSidebarTab("views");
    onOpenCalculator();
  };

  return (
    <aside className="sidebar">
      <div className="sidebar-brand">
        <span className="brand-logo">W</span>
        <div className="brand-text">
          <span className="brand-title">WinNav</span>
          <span className="brand-badge">v2.0</span>
        </div>
      </div>

      <div className="sidebar-contact">
        <p className="contact-intro">如有使用问题请联系开发人员：朝阳，联系方式</p>
        <div className="contact-rows">
          <div className="contact-row">
            <span className="contact-label">微信</span>
            <img className="contact-icon" src="/wechat-icon.png" alt="微信" />
            <span className="contact-colon" aria-hidden>
              ：
            </span>
            <span className="contact-id" title="tiantianhahaha1018">
              tiantianhahaha1018
            </span>
          </div>
          <div className="contact-row">
            <span className="contact-label">QQ</span>
            <img className="contact-icon" src="/qq-icon.png" alt="QQ" />
            <span className="contact-colon" aria-hidden>
              ：
            </span>
            <span className="contact-id" title="1136747328">
              1136747328
            </span>
          </div>
        </div>
      </div>

      <nav className="sidebar-nav">
        <div className="sidebar-tab-switch" role="tablist" aria-label="侧栏切换">
          <button
            type="button"
            role="tab"
            aria-selected={sidebarTab === "groups"}
            className={sidebarTab === "groups" ? "active" : ""}
            onClick={() => setSidebarTab("groups")}
          >
            分组
          </button>
          <button
            type="button"
            role="tab"
            aria-selected={sidebarTab === "views"}
            className={sidebarTab === "views" ? "active" : ""}
            onClick={() => setSidebarTab("views")}
          >
            视图
          </button>
        </div>

        <div className="sidebar-nav-pane" role="tabpanel">
          {sidebarTab === "groups" ? (
            <>
              <button
                type="button"
                className={`nav-item ${activeGroup === "all" && activePanel === "home" ? "active" : ""}`}
                onClick={() => selectGroup("all")}
              >
                <span className="nav-icon" aria-hidden>
                  ◫
                </span>
                全部快捷方式
              </button>
              {groups.map((g) => (
                <button
                  key={g.id}
                  type="button"
                  className={`nav-item ${activeGroup === g.id && activePanel === "home" ? "active" : ""}`}
                  onClick={() => selectGroup(g.id)}
                  onContextMenu={(e) => {
                    e.preventDefault();
                    e.stopPropagation();
                    onGroupContextMenu(e, g);
                  }}
                >
                  <span className="nav-icon" aria-hidden>
                    ◫
                  </span>
                  <span className="nav-item-label">{g.name}</span>
                </button>
              ))}
              <div className="nav-add">
                <input
                  placeholder="新建分组"
                  value={newGroupName}
                  onChange={(e) => onNewGroupName(e.target.value)}
                  onKeyDown={(e) => {
                    if (e.key === "Enter") onAddGroup();
                  }}
                />
              </div>
            </>
          ) : (
            <>
              <button
                type="button"
                className={`nav-item ${activePanel === "stats" ? "active" : ""}`}
                onClick={() => selectView("stats")}
              >
                <span className="nav-icon" aria-hidden>
                  📊
                </span>
                使用统计
              </button>
              <button
                type="button"
                className={`nav-item ${activePanel === "notes" ? "active" : ""}`}
                onClick={() => selectView("notes")}
              >
                <span className="nav-icon" aria-hidden>
                  📝
                </span>
                便签
              </button>
              <button type="button" className="nav-item" onClick={openCalculator}>
                <span className="nav-icon" aria-hidden>
                  🔢
                </span>
                计算器
              </button>
            </>
          )}
        </div>
      </nav>

      <div className="sidebar-footer">
        <button type="button" className="nav-item footer-item" onClick={onOpenSettings}>
          <span className="nav-icon" aria-hidden>
            ⚙
          </span>
          设置
        </button>
        <div className="theme-switch" role="group" aria-label="主题">
          <button
            type="button"
            className={settings.theme === "light" ? "active" : ""}
            title="浅色"
            onClick={() => onThemeChange("light")}
          >
            ☀
          </button>
          <button
            type="button"
            className={settings.theme === "dark" ? "active" : ""}
            title="深色"
            onClick={() => onThemeChange("dark")}
          >
            ☽
          </button>
        </div>
      </div>
    </aside>
  );
}
