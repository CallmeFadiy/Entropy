import { describe, expect, it } from "vitest";

import { mockApi } from "./mock";

describe("mock api", () => {
  it("returns six games with installed and missing states", async () => {
    const games = await mockApi.listGames();
    expect(games).toHaveLength(6);
    expect(games.some((game) => game.status === "missing")).toBe(true);
    expect(games.some((game) => game.status === "installed")).toBe(true);
  });

  it("keeps stats for a missing game", async () => {
    const page = await mockApi.getGame("steel");
    expect(page.installation?.status).toBe("missing");
    expect(page.stats.totalSec).toBeGreaterThan(0);
    expect(page.sessions.length).toBeGreaterThan(0);
  });
});
