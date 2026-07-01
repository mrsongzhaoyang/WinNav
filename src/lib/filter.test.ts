import { describe, expect, it } from "vitest";
import { filterItems } from "./tauri";
import type { NavItem } from "../types";

const items: NavItem[] = [
  {
    id: "1",
    type: "web",
    title: "DeepSeek",
    url: "https://chat.deepseek.com",
    path: null,
    order: 0,
    createdAt: "",
    updatedAt: "",
    groupId: "g1",
  },
  {
    id: "2",
    type: "local",
    title: "软件",
    url: null,
    path: "D:\\软件",
    order: 1,
    createdAt: "",
    updatedAt: "",
    groupId: null,
  },
];

describe("filterItems", () => {
  it("filters by title", () => {
    expect(filterItems(items, "deep", "all")).toHaveLength(1);
  });

  it("filters by group", () => {
    expect(filterItems(items, "", "g1")).toHaveLength(1);
  });
});
