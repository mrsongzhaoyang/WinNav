import { useLayoutEffect, useRef, useState } from "react";
import { createPortal } from "react-dom";

export interface MenuItem {
  label: string;
  onClick?: () => void;
  danger?: boolean;
  children?: MenuItem[];
}

interface Props {
  x: number;
  y: number;
  items: MenuItem[];
  onClose: () => void;
}

function clampMenuPosition(el: HTMLElement, x: number, y: number) {
  const rect = el.getBoundingClientRect();
  const pad = 8;
  let left = x;
  let top = y;
  if (left + rect.width > window.innerWidth - pad) {
    left = window.innerWidth - rect.width - pad;
  }
  if (top + rect.height > window.innerHeight - pad) {
    top = window.innerHeight - rect.height - pad;
  }
  el.style.left = `${Math.max(pad, left)}px`;
  el.style.top = `${Math.max(pad, top)}px`;
}

function MenuRow({
  item,
  onClose,
}: {
  item: MenuItem;
  onClose: () => void;
}) {
  const [open, setOpen] = useState(false);
  const subRef = useRef<HTMLUListElement>(null);
  const rowRef = useRef<HTMLLIElement>(null);

  useLayoutEffect(() => {
    if (!open || !subRef.current || !rowRef.current) return;
    const sub = subRef.current;
    const row = rowRef.current.getBoundingClientRect();
    const subRect = sub.getBoundingClientRect();
    const pad = 8;
    let left = row.right;
    if (left + subRect.width > window.innerWidth - pad) {
      left = row.left - subRect.width;
    }
    let top = row.top;
    if (top + subRect.height > window.innerHeight - pad) {
      top = window.innerHeight - subRect.height - pad;
    }
    sub.style.left = `${left}px`;
    sub.style.top = `${Math.max(pad, top)}px`;
  }, [open, item.children?.length]);

  if (item.children?.length) {
    return (
      <li
        ref={rowRef}
        className="menu-has-sub"
        onMouseEnter={() => setOpen(true)}
        onMouseLeave={() => setOpen(false)}
      >
        <span className="menu-row-label">
          {item.label}
          <span className="menu-chevron" aria-hidden>
            ▸
          </span>
        </span>
        {open && (
          <ul ref={subRef} className="context-menu context-submenu">
            {item.children.map((child) => (
              <MenuRow key={child.label} item={child} onClose={onClose} />
            ))}
          </ul>
        )}
      </li>
    );
  }

  return (
    <li
      className={item.danger ? "danger" : ""}
      onClick={() => {
        item.onClick?.();
        onClose();
      }}
    >
      {item.label}
    </li>
  );
}

export function ContextMenu({ x, y, items, onClose }: Props) {
  const menuRef = useRef<HTMLUListElement>(null);

  useLayoutEffect(() => {
    if (menuRef.current) {
      menuRef.current.style.left = `${x}px`;
      menuRef.current.style.top = `${y}px`;
      clampMenuPosition(menuRef.current, x, y);
    }
  }, [x, y, items]);

  return createPortal(
    <>
      <div className="menu-overlay" onClick={onClose} />
      <ul ref={menuRef} className="context-menu" style={{ left: x, top: y }}>
        {items.map((it) => (
          <MenuRow key={it.label} item={it} onClose={onClose} />
        ))}
      </ul>
    </>,
    document.body,
  );
}
