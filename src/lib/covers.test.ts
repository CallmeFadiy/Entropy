import { describe, expect, it } from "vitest";

import { coverSourceLabel } from "./covers";

describe("coverSourceLabel", () => {
  it("labels Steam sources", () => {
    expect(coverSourceLabel("steam_cdn")).toBe("Steam");
    expect(coverSourceLabel("steam_cache")).toBe("Steam");
  });

  it("labels local sources", () => {
    expect(coverSourceLabel("local")).toBe("Локальный файл");
    expect(coverSourceLabel("artbook")).toBe("Артбук");
    expect(coverSourceLabel("icon")).toBe("Иконка");
    expect(coverSourceLabel("manual")).toBe("Вручную");
    expect(coverSourceLabel("generated")).toBe("Заглушка");
  });

  it("returns null for an unknown source", () => {
    expect(coverSourceLabel(null)).toBeNull();
    expect(coverSourceLabel("something")).toBeNull();
  });
});
