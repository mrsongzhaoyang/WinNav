import { useEffect, useState } from "react";
import type { NavItem, ViewMode } from "../types";
import { api } from "../lib/tauri";

interface Props {
  item: NavItem;
  viewMode: ViewMode;
  selected: boolean;
  checked?: boolean;
  invalid: boolean;
  onOpen: () => void;
  onToggleCheck?: () => void;
  onContextMenu: (e: React.MouseEvent) => void;
}

export function TagCard({
  item,
  viewMode,
  selected,
  checked,
  invalid,
  onOpen,
  onToggleCheck,
  onContextMenu,
}: Props) {
  const [src, setSrc] = useState<string | null>(null);
  const [emoji, setEmoji] = useState<string | null>(null);
  const isTile = viewMode === "tile";

  useEffect(() => {
    if (!item.icon) {
      setEmoji(null);
      setSrc(null);
      return;
    }
    api
      .getIconDisplay(item.icon)
      .then((display) => {
        if (!display) {
          setEmoji(null);
          setSrc(null);
          return;
        }
        if (item.icon?.endsWith(".emoji")) {
          setEmoji(display);
          setSrc(null);
        } else {
          setEmoji(null);
          setSrc(display);
        }
      })
      .catch(() => {
        setEmoji(null);
        setSrc(null);
      });
  }, [item.icon, item.updatedAt]);

  const subtitle = (() => {
    const raw = item.url ?? item.path ?? "";
    if (!raw) {
      if (item.type === "local") return "本地路径";
      if (item.type === "remote") return "远程桌面";
      return "";
    }
    if (item.type === "remote") return `RDP · ${raw}`;
    try {
      if (item.url && item.type === "web") {
        return new URL(item.url).hostname.replace(/^www\./, "");
      }
    } catch {
      /* ignore */
    }
    return raw.length > 40 ? `${raw.slice(0, 40)}…` : raw;
  })();

  const className = [
    "tag-card",
    `view-${viewMode}`,
    item.pinned ? "pinned" : "",
    selected ? "selected" : "",
    checked ? "checked" : "",
    invalid ? "invalid" : "",
  ]
    .filter(Boolean)
    .join(" ");

  const iconSize = isTile ? 52 : 32;

  return (
    <div
      className={className}
      title={item.url ?? item.path ?? item.title}
      onClick={(e) => {
        if ((e.ctrlKey || e.metaKey || e.shiftKey) && onToggleCheck) {
          e.preventDefault();
          onToggleCheck();
          return;
        }
        onOpen();
      }}
      onContextMenu={onContextMenu}
    >
      {onToggleCheck && (
        <span
          className={`card-check ${checked ? "on" : ""}`}
          onClick={(e) => {
            e.stopPropagation();
            onToggleCheck();
          }}
          aria-hidden
        >
          {checked ? "☑" : "☐"}
        </span>
      )}
      {isTile && item.pinned && <span className="card-badge">置顶</span>}
      <div className="tag-icon">
        {emoji ? (
          <span className="emoji-icon">{emoji}</span>
        ) : src ? (
          <img src={src} alt="" width={iconSize} height={iconSize} />
        ) : (
          <span className={`placeholder-icon ${item.type}`}>
            {item.type === "remote" ? "🖥" : item.title.charAt(0).toUpperCase()}
          </span>
        )}
      </div>
      <div className="tag-body">
        <div className="tag-title">{item.title}</div>
        {(isTile || viewMode === "comfortable") && subtitle && (
          <div className="tag-sub">{subtitle}</div>
        )}
      </div>
      {item.pinned && !isTile && <span className="pin-badge">📌</span>}
    </div>
  );
}
