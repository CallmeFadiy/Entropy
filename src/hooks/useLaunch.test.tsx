import { act, renderHook, screen, waitFor } from "@testing-library/react";
import type { ReactNode } from "react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import type { GamePage } from "../api/types";
import { ToastProvider } from "./useToasts";
import { useLaunch } from "./useLaunch";

const mocks = vi.hoisted(() => ({
  launchGame: vi.fn(),
  launchUntracked: vi.fn(),
  getSettings: vi.fn(),
  closeWindow: vi.fn(),
  getGame: vi.fn(),
}));

vi.mock("../api/client", () => ({ api: mocks }));

function wrapper({ children }: { children: ReactNode }) {
  return <ToastProvider>{children}</ToastProvider>;
}

function pageWith(status: string): GamePage {
  return {
    sessions: [{ status }],
  } as unknown as GamePage;
}

describe("useLaunch", () => {
  beforeEach(() => {
    Object.values(mocks).forEach((mock) => mock.mockReset());
    mocks.getSettings.mockResolvedValue({ afterLaunch: "close" });
    mocks.closeWindow.mockResolvedValue(undefined);
    mocks.launchUntracked.mockResolvedValue(undefined);
  });

  afterEach(() => {
    vi.useRealTimers();
  });

  it("closes the window only after the game stays running", async () => {
    vi.useFakeTimers();
    mocks.launchGame.mockResolvedValue({
      status: "running",
      sessionId: "s1",
      error: null,
    });
    mocks.getGame.mockResolvedValue(pageWith("running"));
    const { result } = renderHook(() => useLaunch("ashen"), { wrapper });
    await act(async () => {
      const pending = result.current.launch();
      await vi.advanceTimersByTimeAsync(1600);
      await pending;
    });
    expect(mocks.closeWindow).toHaveBeenCalled();
  });

  it("keeps the window open when the game exits immediately", async () => {
    vi.useFakeTimers();
    mocks.launchGame.mockResolvedValue({
      status: "running",
      sessionId: "s1",
      error: null,
    });
    mocks.getGame.mockResolvedValue({
      sessions: [{ status: "ended", exitCode: 1, error: null }],
    } as unknown as GamePage);
    const { result } = renderHook(() => useLaunch("ashen"), { wrapper });
    await act(async () => {
      const pending = result.current.launch();
      await vi.advanceTimersByTimeAsync(1600);
      await pending;
    });
    expect(result.current.state).toBe("idle");
    expect(
      screen.getByText(/Игра завершилась сразу после запуска/),
    ).toBeInTheDocument();
    expect(mocks.closeWindow).not.toHaveBeenCalled();
  });

  it("keeps the window open and reports a failed launch", async () => {
    mocks.launchGame.mockResolvedValue({
      status: "failed",
      sessionId: "s1",
      error: "boom",
    });
    const { result } = renderHook(() => useLaunch("ashen"), { wrapper });
    await act(async () => {
      await result.current.launch();
    });
    expect(result.current.state).toBe("idle");
    expect(await screen.findByText("boom")).toBeInTheDocument();
    expect(mocks.closeWindow).not.toHaveBeenCalled();
  });

  it("keeps the window open on a tracker timeout", async () => {
    mocks.launchGame.mockResolvedValue({
      status: "timeout",
      sessionId: "s1",
      error: "tracker did not confirm",
    });
    const { result } = renderHook(() => useLaunch("ashen"), { wrapper });
    await act(async () => {
      await result.current.launch();
    });
    expect(result.current.state).toBe("idle");
    expect(
      await screen.findByText("tracker did not confirm"),
    ).toBeInTheDocument();
    expect(mocks.closeWindow).not.toHaveBeenCalled();
  });

  it("offers an untracked launch when elevation is required", async () => {
    mocks.launchGame.mockResolvedValue({
      status: "failed",
      sessionId: "s1",
      error: "elevation_required",
    });
    const { result } = renderHook(() => useLaunch("ashen"), { wrapper });
    await act(async () => {
      await result.current.launch();
    });
    expect(result.current.elevationRequired).toBe(true);
    await act(async () => {
      await result.current.launchUntracked();
    });
    expect(mocks.launchUntracked).toHaveBeenCalledWith("ashen");
    expect(result.current.elevationRequired).toBe(false);
  });

  it("polls in keep mode and calls onEnded when the session ends", async () => {
    vi.useFakeTimers();
    mocks.getSettings.mockResolvedValue({ afterLaunch: "keep" });
    mocks.launchGame.mockResolvedValue({
      status: "running",
      sessionId: "s1",
      error: null,
    });
    mocks.getGame.mockResolvedValue(pageWith("ended"));
    const onEnded = vi.fn();
    const { result } = renderHook(() => useLaunch("ashen", onEnded), { wrapper });

    await act(async () => {
      await result.current.launch();
    });
    expect(result.current.state).toBe("running");

    await act(async () => {
      await vi.advanceTimersByTimeAsync(2100);
    });
    expect(result.current.state).toBe("idle");
    expect(onEnded).toHaveBeenCalled();
  });
});
