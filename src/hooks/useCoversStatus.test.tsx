import { act, renderHook, waitFor } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";

import type { CoversProgress } from "../api/types";
import { useCoversStatus } from "./useCoversStatus";

const mocks = vi.hoisted(() => ({
  onCoversProgress: vi.fn(),
  onCoversDone: vi.fn(),
}));

vi.mock("../api/client", () => ({ api: mocks }));

describe("useCoversStatus", () => {
  let progressListener: ((event: CoversProgress) => void) | undefined;
  let doneListener: (() => void) | undefined;

  beforeEach(() => {
    progressListener = undefined;
    doneListener = undefined;
    Object.values(mocks).forEach((mock) => mock.mockReset());
    mocks.onCoversProgress.mockImplementation(
      async (callback: (event: CoversProgress) => void) => {
        progressListener = callback;
        return () => undefined;
      },
    );
    mocks.onCoversDone.mockImplementation(async (callback: () => void) => {
      doneListener = callback;
      return () => undefined;
    });
  });

  it("tracks cover progress and clears it on done", async () => {
    const { result } = renderHook(() => useCoversStatus());
    await waitFor(() => expect(progressListener).toBeDefined());
    expect(result.current.running).toBe(false);

    act(() => progressListener?.({ done: 2, total: 5 }));
    expect(result.current.running).toBe(true);
    expect(result.current.progress).toEqual({ done: 2, total: 5 });

    act(() => doneListener?.());
    expect(result.current.running).toBe(false);
    expect(result.current.progress).toBeNull();
  });
});
