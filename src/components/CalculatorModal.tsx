import { useState } from "react";
import { createPortal } from "react-dom";

interface Props {
  onClose: () => void;
}

function safeEval(expr: string): string {
  const cleaned = expr.replace(/[^0-9+\-*/().%\s]/g, "");
  if (!cleaned.trim()) return "";
  try {
    // eslint-disable-next-line no-new-func
    const v = Function(`"use strict"; return (${cleaned})`)();
    if (typeof v === "number" && Number.isFinite(v)) return String(Math.round(v * 1e10) / 1e10);
  } catch {
    /* ignore */
  }
  return "错误";
}

export function CalculatorModal({ onClose }: Props) {
  const [expr, setExpr] = useState("");
  const [result, setResult] = useState("");

  const keys = [
    "7", "8", "9", "/",
    "4", "5", "6", "*",
    "1", "2", "3", "-",
    "0", ".", "(", ")",
    "C", "←", "=", "+",
  ];

  const onKey = (k: string) => {
    if (k === "C") {
      setExpr("");
      setResult("");
      return;
    }
    if (k === "←") {
      setExpr((e) => e.slice(0, -1));
      return;
    }
    if (k === "=") {
      setResult(safeEval(expr));
      return;
    }
    setExpr((e) => e + k);
  };

  return createPortal(
    <div className="modal-overlay" onClick={onClose}>
      <div className="modal calc-modal" onClick={(e) => e.stopPropagation()}>
        <div className="modal-head">
          <h3>计算器</h3>
          <button type="button" className="icon-btn" onClick={onClose} aria-label="关闭">
            ×
          </button>
        </div>
        <input
          className="calc-display"
          value={expr}
          onChange={(e) => setExpr(e.target.value)}
          onKeyDown={(e) => {
            if (e.key === "Enter") setResult(safeEval(expr));
          }}
          placeholder="输入算式"
        />
        {result && <p className="calc-result">= {result}</p>}
        <div className="calc-keys">
          {keys.map((k) => (
            <button key={k} type="button" className="calc-key" onClick={() => onKey(k)}>
              {k}
            </button>
          ))}
        </div>
      </div>
    </div>,
    document.body,
  );
}
