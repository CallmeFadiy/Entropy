import { render, screen } from "@testing-library/react";
import { MemoryRouter } from "react-router-dom";
import { describe, expect, it, vi } from "vitest";

import { Topbar } from "./Topbar";

vi.mock("../hooks/useScanStatus", () => ({
  useScanStatus: () => ({ running: false, progress: null }),
}));

vi.mock("../hooks/useCoversStatus", () => ({
  useCoversStatus: () => ({
    running: true,
    progress: { done: 2, total: 5 },
  }),
}));

describe("Topbar", () => {
  it("shows cover progress when the scan is idle", () => {
    render(
      <MemoryRouter>
        <Topbar />
      </MemoryRouter>,
    );
    expect(screen.getByText("ОБЛОЖКИ 2/5")).toBeInTheDocument();
  });
});
