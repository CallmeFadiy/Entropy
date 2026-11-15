import { describe, expect, it } from "vitest";

import { formatBytes, formatDuration } from "./format";
import { initials } from "./initials";

describe("format", () => {
  it("formats hours and minutes with Russian decimal comma", () => {
    expect(formatDuration(153_720)).toBe("42,7 ч");
    expect(formatDuration(2_760)).toBe("46 мин");
    expect(formatDuration(20)).toBe("20 сек");
    expect(formatDuration(0)).toBe("0 сек");
  });

  it("formats bytes", () => {
    expect(formatBytes(19_756_849_561)).toBe("18,4 ГБ");
    expect(formatBytes(null)).toBe("…");
  });

  it("builds initials for Latin and Cyrillic titles", () => {
    expect(initials("Ashen Vale")).toBe("AV");
    expect(initials("Стальная Тень")).toBe("СТ");
    expect(initials("Driftwood")).toBe("DR");
  });
});
