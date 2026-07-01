import { useState } from "react";
import { createPortal } from "react-dom";
import type { NavItem } from "../types";

interface Props {
  item: NavItem;
  onClose: () => void;
  onSave: (
    title: string,
    username: string,
    password: string | null,
  ) => Promise<void>;
}

export function RemoteEditModal({ item, onClose, onSave }: Props) {
  const [title, setTitle] = useState(item.title);
  const [username, setUsername] = useState(item.rdpUsername ?? "");
  const [password, setPassword] = useState("");
  const [clearPass, setClearPass] = useState(false);
  const [saving, setSaving] = useState(false);

  return createPortal(
    <div className="modal-overlay" onClick={onClose}>
      <div className="modal" onClick={(e) => e.stopPropagation()}>
        <h3>远程桌面凭据</h3>
        <p className="modal-hint">{item.url}</p>
        <label className="field-label">
          显示名称
          <input value={title} onChange={(e) => setTitle(e.target.value)} />
        </label>
        <label className="field-label">
          用户名
          <input
            value={username}
            onChange={(e) => setUsername(e.target.value)}
            autoComplete="username"
          />
        </label>
        <label className="field-label">
          密码（留空不修改；勾选下方可清除已存密码）
          <input
            type="password"
            value={password}
            onChange={(e) => setPassword(e.target.value)}
            placeholder={item.rdpPasswordEnc ? "已保存（输入新密码覆盖）" : ""}
            autoComplete="new-password"
          />
        </label>
        <label className="checkbox-row">
          <input
            type="checkbox"
            checked={clearPass}
            onChange={(e) => setClearPass(e.target.checked)}
          />
          清除已保存的密码
        </label>
        <p className="modal-hint small">
          密码使用本机密钥加密，仅存于当前配置目录，不会写入导出 JSON。
        </p>
        <div className="modal-actions">
          <button type="button" onClick={onClose}>
            取消
          </button>
          <button
            type="button"
            className="btn-primary"
            disabled={saving}
            onClick={() => {
              setSaving(true);
              const pw = clearPass ? "" : password || null;
              void onSave(title, username, pw).finally(() => setSaving(false));
            }}
          >
            保存
          </button>
        </div>
      </div>
    </div>,
    document.body,
  );
}
