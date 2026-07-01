import { useCallback, useEffect, useState } from "react";
import type { Note } from "../types";

function newNote(): Note {
  const now = new Date().toISOString();
  return {
    id: crypto.randomUUID(),
    title: "新便签",
    content: "",
    createdAt: now,
    updatedAt: now,
  };
}

interface Props {
  notes: Note[];
  onSave: (notes: Note[]) => Promise<void>;
}

export function NotesPanel({ notes: initial, onSave }: Props) {
  const [notes, setNotes] = useState<Note[]>(initial);
  const [activeId, setActiveId] = useState<string | null>(initial[0]?.id ?? null);

  useEffect(() => {
    setNotes(initial);
    if (!activeId && initial[0]) setActiveId(initial[0].id);
  }, [initial, activeId]);

  const active = notes.find((n) => n.id === activeId);

  const persist = useCallback(
    async (next: Note[]) => {
      setNotes(next);
      await onSave(next);
    },
    [onSave],
  );

  const updateActive = (patch: Partial<Note>) => {
    if (!activeId) return;
    const now = new Date().toISOString();
    const next = notes.map((n) =>
      n.id === activeId ? { ...n, ...patch, updatedAt: now } : n,
    );
    void persist(next);
  };

  return (
    <div className="notes-panel">
      <div className="notes-list">
        <button
          type="button"
          className="btn-primary btn-sm"
          onClick={() => {
            const n = newNote();
            const next = [n, ...notes];
            setActiveId(n.id);
            void persist(next);
          }}
        >
          + 新建
        </button>
        {notes.map((n) => (
          <button
            key={n.id}
            type="button"
            className={`notes-item ${activeId === n.id ? "active" : ""}`}
            onClick={() => setActiveId(n.id)}
          >
            {n.title || "无标题"}
          </button>
        ))}
      </div>
      {active ? (
        <div className="notes-editor">
          <input
            className="notes-title-input"
            value={active.title}
            onChange={(e) => updateActive({ title: e.target.value })}
            placeholder="标题"
          />
          <textarea
            className="notes-body"
            value={active.content}
            onChange={(e) => updateActive({ content: e.target.value })}
            placeholder="写点什么…"
          />
          <button
            type="button"
            className="btn-outline btn-sm danger-text"
            onClick={() => {
              if (!confirm("删除这条便签？")) return;
              const next = notes.filter((n) => n.id !== activeId);
              setActiveId(next[0]?.id ?? null);
              void persist(next);
            }}
          >
            删除便签
          </button>
        </div>
      ) : (
        <p className="panel-muted">点击「新建」开始记录</p>
      )}
    </div>
  );
}
