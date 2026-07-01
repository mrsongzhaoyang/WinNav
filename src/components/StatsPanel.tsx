import { useEffect, useState } from "react";
import { api } from "../lib/tauri";
import type { UsageStats } from "../types";

export function StatsPanel() {
  const [stats, setStats] = useState<UsageStats | null>(null);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    void api
      .getUsageStats()
      .then(setStats)
      .finally(() => setLoading(false));
  }, []);

  if (loading) return <p className="panel-muted">加载统计…</p>;
  if (!stats) return <p className="panel-muted">暂无数据</p>;

  const maxTop = Math.max(1, ...stats.topItems.map((i) => i.openCount));
  const maxHeat = Math.max(1, ...stats.heatmap.map((d) => d.count));
  const recentHeat = stats.heatmap.slice(-56);

  return (
    <div className="stats-panel">
      <div className="stats-summary">
        <div className="stat-card">
          <span className="stat-num">{stats.totalOpens}</span>
          <span className="stat-label">总打开次数</span>
        </div>
        <div className="stat-card">
          <span className="stat-num">{stats.unusedItems.length}</span>
          <span className="stat-label">从未打开</span>
        </div>
      </div>

      <section className="stats-section">
        <h3>最常用</h3>
        {stats.topItems.length === 0 ? (
          <p className="panel-muted">尚无打开记录</p>
        ) : (
          <ul className="stats-bars">
            {stats.topItems.map((item) => (
              <li key={item.id}>
                <span className="stats-bar-title" title={item.title}>
                  {item.title}
                </span>
                <div className="stats-bar-track">
                  <div
                    className="stats-bar-fill"
                    style={{ width: `${(item.openCount / maxTop) * 100}%` }}
                  />
                </div>
                <span className="stats-bar-val">{item.openCount}</span>
              </li>
            ))}
          </ul>
        )}
      </section>

      <section className="stats-section">
        <h3>从未打开（可清理）</h3>
        {stats.unusedItems.length === 0 ? (
          <p className="panel-muted">所有项都至少打开过一次</p>
        ) : (
          <ul className="stats-unused">
            {stats.unusedItems.map((item) => (
              <li key={item.id}>{item.title}</li>
            ))}
          </ul>
        )}
      </section>

      <section className="stats-section">
        <h3>使用热力图（近 8 周按日）</h3>
        {recentHeat.length === 0 ? (
          <p className="panel-muted">打开快捷方式后会出现热力数据</p>
        ) : (
          <div className="heatmap">
            {recentHeat.map((d) => (
              <div
                key={d.date}
                className="heatmap-cell"
                title={`${d.date}: ${d.count} 次`}
                style={{
                  opacity: 0.15 + (d.count / maxHeat) * 0.85,
                }}
              />
            ))}
          </div>
        )}
      </section>
    </div>
  );
}
