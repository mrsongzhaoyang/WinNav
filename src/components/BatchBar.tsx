import type { Group } from "../types";

interface Props {
  count: number;
  groups: Group[];
  onClear: () => void;
  onDelete: () => void;
  onMove: (groupId: string | null) => void;
  onSetIcon: () => void;
}

export function BatchBar({
  count,
  groups,
  onClear,
  onDelete,
  onMove,
  onSetIcon,
}: Props) {
  if (count === 0) return null;
  return (
    <div className="batch-bar">
      <span className="batch-count">已选 {count} 项</span>
      <button type="button" className="btn-outline btn-sm" onClick={onSetIcon}>
        批量改图标
      </button>
      <select
        className="batch-select"
        defaultValue=""
        onChange={(e) => {
          const v = e.target.value;
          if (v === "") return;
          onMove(v === "__none__" ? null : v);
          e.target.value = "";
        }}
      >
        <option value="">移动到分组…</option>
        {groups.map((g) => (
          <option key={g.id} value={g.id}>
            {g.name}
          </option>
        ))}
        <option value="__none__">未分组</option>
      </select>
      <button type="button" className="btn-outline btn-sm danger-text" onClick={onDelete}>
        批量删除
      </button>
      <button type="button" className="btn-outline btn-sm" onClick={onClear}>
        取消选择
      </button>
    </div>
  );
}
