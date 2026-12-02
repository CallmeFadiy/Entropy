import { render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it, vi } from "vitest";

import type { Settings } from "../api/types";
import { OnboardingPage } from "./OnboardingPage";

const mocks = vi.hoisted(() => ({
  pickRootFolder: vi.fn(),
  setSettings: vi.fn(),
  scanLibrary: vi.fn(),
}));

vi.mock("../api/client", () => ({ api: mocks }));

const saved: Settings = {
  rootPath: "D:\\Games",
  afterLaunch: "close",
  returnAfterGame: true,
  downloadCovers: false,
  showHidden: false,
  steamgriddbEnabled: false,
  steamgriddbApiKey: null,
  dataDir: "C:\\data",
  dbPath: "C:\\data\\library.db",
  appVersion: "0.1.0",
};

describe("OnboardingPage", () => {
  beforeEach(() => {
    Object.values(mocks).forEach((mock) => mock.mockReset());
    mocks.pickRootFolder.mockResolvedValue("D:\\Games");
    mocks.setSettings.mockResolvedValue(saved);
    mocks.scanLibrary.mockResolvedValue(undefined);
  });

  it("asks for cover consent and sends the choice", async () => {
    const onComplete = vi.fn();
    render(<OnboardingPage onComplete={onComplete} />);

    const consent = screen.getByRole("checkbox", {
      name: /Скачивать обложки из Steam/,
    });
    expect(consent).toBeChecked();
    await userEvent.click(consent);
    await userEvent.click(
      screen.getByRole("button", { name: "Выбрать папку" }),
    );

    await waitFor(() =>
      expect(mocks.setSettings).toHaveBeenCalledWith({
        rootPath: "D:\\Games",
        downloadCovers: false,
      }),
    );
    expect(mocks.scanLibrary).toHaveBeenCalled();
    expect(onComplete).toHaveBeenCalledWith(saved);
  });
});
