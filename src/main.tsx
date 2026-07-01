import React from "react";
import ReactDOM from "react-dom/client";
import App from "./App";
import "./index.css";

// 屏蔽 WebView2/Chromium 自带右键（刷新、另存为、检查等），仅保留应用自定义菜单
document.addEventListener(
  "contextmenu",
  (e) => {
    e.preventDefault();
  },
  { capture: true },
);

ReactDOM.createRoot(document.getElementById("root")!).render(
  <React.StrictMode>
    <App />
  </React.StrictMode>,
);
