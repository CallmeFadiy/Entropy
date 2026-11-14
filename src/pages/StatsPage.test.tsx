import { render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it, vi } from "vitest";

import type { StatsPage as StatsPageDto } from "../api/types";
import { StatsPage } from "./StatsPage";

const mocks = vi.hoisted(() => ({ getStats: vi.fn() }));

vi.mock("../api/client", () => ({ api: mocks }));

const fixture: StatsPageDto = {
  totalSec: 153_720,
  gamesPlayed: 4,
  sessionCount: 63,
  averageSec: 2_440,
  top: [
    { id: "ashen", title: "Ashen Vale", totalSec: 153_720 },
    { id: "neon", title: "Neon Drift", totalSec: 40_320 },
  ],
  recent: [
    {
      gameId: "ashen",
      gameTitle: "Ashen Vale",
      startedAt: "2026-11-14T20:00:00Z",
      durationSec: 3_600,
      status: "ended",
    },
  ],
};

describe("StatsPage", () => {
  beforeEach(() => {
    mocks.getStats.mockReset();
    mocks.getStats.mockResolvedValue(fixture);
  });

  it("renders summary, top games and recent sessions", async () => {
    render(<StatsPage />);
    expect(await screen.findByText("всего в играх")).toBeInTheDocument();
    expect(screen.getAllByText("Ashen Vale").length).toBeGreaterThan(0);
    expect(screen.getAllByText("42,7 ч").length).toBeGreaterThan(0);
    expect(screen.getByText("30 дней")).toBeInTheDocument();
  });

  it("refetches for the 30-day period", async () => {
    render(<StatsPage />);
    await screen.findByText("всего в играх");
    await userEvent.click(screen.getByText("30 дней"));
    await waitFor(() => expect(mocks.getStats).toHaveBeenCalledWith(30));
  });

  it("shows an empty state without sessions", async () => {
    mocks.getStats.mockResolvedValue({ ...fixture, sessionCount: 0, top: [], recent: [] });
    render(<StatsPage />);
    expect(await screen.findByText("Пока нет ни одной сессии")).toBeInTheDocument();
  });
});
