import { useCallback, useEffect, useState } from "react";
import { createPortal } from "react-dom";

const ICONIFY_SEARCH = "https://api.iconify.design/search";
const POPULAR: string[] = [
  "mdi:web",
  "mdi:home",
  "mdi:folder-outline",
  "mdi:remote-desktop",
  "mdi:application",
  "mdi:star",
  "mdi:bookmark",
  "mdi:link",
  "mdi:cloud",
  "mdi:email",
  "mdi:chat",
  "mdi:gamepad-variant",
  "simple-icons:baidu",
  "simple-icons:google",
  "simple-icons:github",
  "simple-icons:bilibili",
  "simple-icons:wechat",
  "simple-icons:taobao",
  "simple-icons:microsoft",
  "simple-icons:apple",
  "logos:chrome",
  "logos:firefox",
  "logos:visual-studio-code",
];

export function iconifyPreviewUrl(spec: string, size = 40): string {
  const i = spec.indexOf(":");
  if (i < 0) return "";
  const col = spec.slice(0, i);
  const name = spec.slice(i + 1);
  return `https://api.iconify.design/${col}/${name}.svg?height=${size}`;
}

interface Props {
  itemTitle: string;
  itemId: string;
  onClose: () => void;
  onPick: (iconifySpec: string) => Promise<void>;
  onPickLocalFile?: (itemId: string) => Promise<void>;
  onPickClipboard?: (itemId: string) => Promise<void>;
}

export function IconPicker({
  itemTitle,
  itemId,
  onClose,
  onPick,
  onPickLocalFile,
  onPickClipboard,
}: Props) {
  const [query, setQuery] = useState("");
  const [icons, setIcons] = useState<string[]>(POPULAR);
  const [loading, setLoading] = useState(false);
  const [emoji, setEmoji] = useState("");
  const [applying, setApplying] = useState<string | null>(null);

  const search = useCallback(async (q: string) => {
    const trimmed = q.trim();
    if (!trimmed) {
      setIcons(POPULAR);
      return;
    }
    setLoading(true);
    try {
      const res = await fetch(
        `${ICONIFY_SEARCH}?query=${encodeURIComponent(trimmed)}&limit=60`,
      );
      if (!res.ok) throw new Error("search failed");
      const data = (await res.json()) as { icons?: string[] };
      setIcons(data.icons?.length ? data.icons : []);
    } catch {
      setIcons([]);
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    const t = setTimeout(() => void search(query), 280);
    return () => clearTimeout(t);
  }, [query, search]);

  const handlePick = async (spec: string) => {
    setApplying(spec);
    try {
      await onPick(spec);
      onClose();
    } finally {
      setApplying(null);
    }
  };

  return createPortal(
    <div className="modal-overlay" onClick={onClose}>
      <div
        className="modal icon-picker-modal"
        onClick={(e) => e.stopPropagation()}
      >
        <div className="settings-header">
          <h2>选择图标</h2>
          <button type="button" className="icon-btn" onClick={onClose} aria-label="关闭">
            ✕
          </button>
        </div>
        <p className="icon-picker-hint">为「{itemTitle}」选择图标</p>
        <div className="icon-picker-sources">
          {onPickLocalFile && (
            <button
              type="button"
              className="btn-outline btn-sm"
              onClick={() => void onPickLocalFile(itemId).then(onClose)}
            >
              本地图片…
            </button>
          )}
          {onPickClipboard && (
            <button
              type="button"
              className="btn-outline btn-sm"
              onClick={() => void onPickClipboard(itemId).then(onClose)}
            >
              剪贴板截图
            </button>
          )}
          <span className="icon-picker-sources-hint">
            截图：Win+Shift+S 后点「剪贴板截图」
          </span>
        </div>
        <p className="icon-picker-subhint">或从 Iconify 图标库搜索</p>
        <input
          className="icon-picker-search"
          placeholder="搜索图标，如 home、folder、baidu…"
          value={query}
          onChange={(e) => setQuery(e.target.value)}
          autoFocus
        />
        {loading ? (
          <p className="icon-picker-status">搜索中…</p>
        ) : icons.length === 0 ? (
          <p className="icon-picker-status">未找到匹配图标</p>
        ) : (
          <div className="icon-picker-grid">
            {icons.map((spec) => {
              const collection = spec.split(":")[0] ?? "";
              const mono = collection === "mdi" || collection === "carbon";
              return (
              <button
                key={spec}
                type="button"
                className="icon-picker-cell"
                data-mono={mono ? "1" : "0"}
                title={spec}
                disabled={!!applying}
                onClick={() => void handlePick(spec)}
              >
                <img src={iconifyPreviewUrl(spec, 36)} alt="" width={36} height={36} />
                <span className="icon-picker-label">{spec.split(":").pop()}</span>
              </button>
            );
            })}
          </div>
        )}
        <div className="icon-picker-emoji">
          <span>或使用 emoji：</span>
          <input
            placeholder="如 🚀"
            value={emoji}
            maxLength={4}
            onChange={(e) => setEmoji(e.target.value)}
          />
          <button
            type="button"
            className="btn-outline"
            disabled={!emoji.trim() || !!applying}
            onClick={async () => {
              setApplying("emoji");
              try {
                await onPick(`emoji:${emoji.trim()}`);
                onClose();
              } finally {
                setApplying(null);
              }
            }}
          >
            应用
          </button>
        </div>
      </div>
    </div>,
    document.body,
  );
}
