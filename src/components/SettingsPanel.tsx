import { useEffect, useState } from "react";
import { createPortal } from "react-dom";
import type { AppData, Group, Settings } from "../types";
import { api } from "../lib/tauri";

interface Props {
  settings: Settings;
  groups: Group[];
  onClose: () => void;
  onSave: (s: Settings) => void;
  onDataChange: (d: AppData) => void;
  onToast: (msg: string) => void;
}

export function SettingsPanel({
  settings,
  groups,
  onClose,
  onSave,
  onDataChange,
  onToast,
}: Props) {
  const [s, setS] = useState(settings);
  const [backups, setBackups] = useState<
    { filename: string; createdAt: string; size: number }[]
  >([]);
  const [exportPw, setExportPw] = useState("");
  const [importPw, setImportPw] = useState("");

  useEffect(() => {
    void api.listBackups().then(setBackups).catch(() => {});
  }, []);

  const refreshBackups = () => {
    api.listBackups().then(setBackups).catch(() => {});
  };

  const formatSize = (n: number) =>
    n < 1024 ? `${n} B` : n < 1024 * 1024 ? `${(n / 1024).toFixed(1)} KB` : `${(n / 1024 / 1024).toFixed(1)} MB`;

  return createPortal(
    <div className="modal-overlay" onClick={onClose}>
      <div className="modal settings-modal" onClick={(e) => e.stopPropagation()}>
        <div className="settings-header">
          <h2>设置</h2>
          <button type="button" className="icon-btn" onClick={onClose} aria-label="关闭">
            ✕
          </button>
        </div>

        <section className="settings-section">
          <h3>数据</h3>
          <div className="settings-btn-row">
            <button
              type="button"
              onClick={() =>
                api
                  .importData("merge", importPw || undefined)
                  .then(onDataChange)
                  .then(() => onToast("已合并导入"))
              }
            >
              导入（合并）
            </button>
            <button
              type="button"
              onClick={() => {
                if (confirm("覆盖导入将替换当前全部标签，是否继续？")) {
                  api
                    .importData("replace", importPw || undefined)
                    .then(onDataChange)
                    .then(() => onToast("已覆盖导入"));
                }
              }}
            >
              覆盖导入
            </button>
            <button
              type="button"
              onClick={() =>
                api
                  .exportData(exportPw || undefined)
                  .then((p) => p && onToast(`已导出到 ${p}`))
              }
            >
              导出
            </button>
            <button
              type="button"
              className="danger"
              onClick={() => {
                if (confirm("确定清空全部标签？此操作不可恢复。")) {
                  api
                    .clearAll()
                    .then(() => api.loadData())
                    .then(onDataChange)
                    .then(() => onToast("已清空"));
                }
              }}
            >
              清空全部
            </button>
          </div>
          <label className="settings-inline">
            导出密码（可选）
            <input
              type="password"
              value={exportPw}
              onChange={(e) => setExportPw(e.target.value)}
              placeholder="留空为普通 JSON"
            />
          </label>
          <label className="settings-inline">
            导入密码（加密文件时填写）
            <input
              type="password"
              value={importPw}
              onChange={(e) => setImportPw(e.target.value)}
            />
          </label>
        </section>

        <section className="settings-section">
          <h3>备份</h3>
          {backups.length === 0 ? (
            <p className="settings-hint">暂无自动备份（保存数据时会生成）</p>
          ) : (
            <ul className="backup-list">
              {backups.map((b) => (
                <li key={b.filename}>
                  <span className="backup-meta">
                    <strong>{b.filename}</strong>
                    <small>{formatSize(b.size)}</small>
                  </span>
                  <span className="backup-actions">
                    <button
                      type="button"
                      onClick={async () => {
                        if (!confirm(`确定用 ${b.filename} 恢复？将替换当前列表。`)) return;
                        const data = await api.restoreBackup(b.filename);
                        onDataChange(data);
                        onToast("已从备份恢复");
                      }}
                    >
                      恢复
                    </button>
                    <button
                      type="button"
                      className="danger"
                      onClick={async () => {
                        if (!confirm(`确定删除备份 ${b.filename}？`)) return;
                        await api.deleteBackup(b.filename);
                        refreshBackups();
                        onToast("已删除备份");
                      }}
                    >
                      删除
                    </button>
                  </span>
                </li>
              ))}
            </ul>
          )}
        </section>

        <section className="settings-section">
          <h3>分组管理</h3>
          {groups.length === 0 ? (
            <p className="settings-hint">暂无自定义分组，在主界面 Tab 栏可添加</p>
          ) : (
            <ul className="group-manage-list">
              {groups.map((g) => (
                <li key={g.id}>
                  <span>{g.name}</span>
                  <button
                    type="button"
                    className="danger"
                    onClick={async () => {
                      if (!confirm(`删除分组「${g.name}」？组内标签将变为未分组。`)) return;
                      await api.removeGroup(g.id);
                      onDataChange(await api.loadData());
                      onToast("已删除分组");
                    }}
                  >
                    删除
                  </button>
                </li>
              ))}
            </ul>
          )}
        </section>

        <section className="settings-section">
          <h3>Chrome 书签</h3>
          <p className="settings-hint">
            优先读取本机 Chrome 的 Bookmarks（需先完全退出 Chrome，否则会读不到）。
            也可选择从 chrome://bookmarks 导出的 .html 文件。导入到「网页」分组，重复 URL 将跳过。
          </p>
          <button
            type="button"
            className="btn-outline"
            onClick={() =>
              api
                .importChromeBookmarks(null, true)
                .then(async (r) => {
                  onDataChange(await api.loadData());
                  onToast(
                    `书签导入完成：新增 ${r.added} 条，跳过 ${r.skipped} 条重复`,
                  );
                })
                .catch((e) => onToast(String(e)))
            }
          >
            导入 Chrome 书签
          </button>
        </section>

        <section className="settings-section">
          <h3>外观与行为</h3>
          <label>
            主题
            <select
              value={s.theme}
              onChange={(e) => setS({ ...s, theme: e.target.value })}
            >
              <option value="dark">暗色导航（默认）</option>
              <option value="light">浅色导航</option>
            </select>
          </label>
          <label>
            视图
            <select
              value={s.viewMode}
              onChange={(e) => setS({ ...s, viewMode: e.target.value })}
            >
              <option value="tile">导航宫格（推荐）</option>
              <option value="compact">紧凑列表</option>
              <option value="list">单行列表</option>
              <option value="comfortable">舒适卡片</option>
            </select>
          </label>
          <label>
            排序
            <select
              value={s.sortMode}
              onChange={(e) => setS({ ...s, sortMode: e.target.value })}
            >
              <option value="manual">手动</option>
              <option value="name">名称</option>
              <option value="recent">最近打开</option>
              <option value="count">打开次数</option>
            </select>
          </label>
          <label>
            配置档
            <select
              value={s.profile}
              onChange={(e) => setS({ ...s, profile: e.target.value })}
            >
              <option value="default">默认</option>
              <option value="work">工作</option>
              <option value="personal">个人</option>
            </select>
          </label>
          <label className="checkbox">
            <input
              type="checkbox"
              checked={s.portable}
              onChange={(e) => setS({ ...s, portable: e.target.checked })}
            />
            便携模式（需重启）
          </label>
          <label className="checkbox">
            <input
              type="checkbox"
              checked={!!s.widgetMode}
              onChange={(e) => setS({ ...s, widgetMode: e.target.checked })}
            />
            桌面小窗模式（置顶 + 紧凑窗口，保存后生效）
          </label>
        </section>

        <div className="modal-actions">
          <button type="button" className="primary" onClick={() => onSave(s)}>
            保存设置
          </button>
          <button type="button" onClick={onClose}>
            关闭
          </button>
        </div>
      </div>
    </div>,
    document.body,
  );
}
