import type {
  Collection,
  CoverUpdated,
  CoversProgress,
  CoversSummary,
  GameCard,
  GamePage,
  GameSizeEvent,
  InitialRoute,
  LaunchResult,
  ScanProgress,
  ScanSummary,
  Settings,
  SettingsPatch,
  StatsPage,
  UpdateGamePatch,
} from "./types";

const now = new Date();
const daysAgo = (days: number) =>
  new Date(now.getTime() - days * 86_400_000).toISOString();

function session(
  id: string,
  days: number,
  durationSec: number,
  status = "ended",
): GamePage["sessions"][number] {
  return {
    id,
    startedAt: daysAgo(days),
    endedAt: daysAgo(days),
    durationSec,
    exitCode: status === "ended" ? 0 : 1,
    status,
    error: null,
  };
}

const pages: Record<string, GamePage> = {
  ashen: {
    game: {
      id: "ashen",
      title: "Ashen Vale",
      description:
        "Мрачное фэнтези о страннике, который ищет исчезнувший город. Исследование без маркеров, тихие деревни и лес, который меняется после каждого визита.",
      notes: "Начать второе прохождение на «Исследователе». Сохранить перед мостом.",
      developer: "Grey Lantern",
      releaseYear: 2024,
      tags: ["RPG", "Открытый мир", "Атмосфера"],
      coverFile: null,
      backdropFile: null,
      accent: "#d9a441",
      coverSource: null,
      hidden: false,
      heroFile: null,
      logoFile: null,
      manualFields: [],
    },
    installation: {
      id: "i-ashen",
      rootPath: "D:\\Games\\Ashen Vale",
      exePath: "D:\\Games\\Ashen Vale\\AshenVale.exe",
      workingDir: "D:\\Games\\Ashen Vale",
      args: "",
      status: "installed",
      candidates: [],
      manualFields: [],
      exeSize: 18_400_000_000,
      installSizeBytes: 19_756_849_561,
      version: "1.3.2",
    },
    stats: { totalSec: 153_720, sessionCount: 63, lastPlayed: daysAgo(1) },
    sessions: [
      session("s-a1", 1, 6_720),
      session("s-a2", 3, 11_880),
      session("s-a3", 5, 2_760, "failed"),
      session("s-a4", 8, 7_500),
    ],
    needsChoice: false,
    collections: [],
  },
  neon: {
    game: {
      id: "neon",
      title: "Neon Drift",
      description:
        "Ночные трассы, синтетический закат и машина, которая держится на честном слове. Короткие заезды по 4–6 минут, только свой рекорд.",
      notes: "Открыть машину «Vanta». Трасса 7 — не срезать, игра падает в конце.",
      developer: "Nightline Studio",
      releaseYear: 2025,
      tags: ["Гонки", "Аркада", "Синтвейв"],
      coverFile: null,
      backdropFile: null,
      accent: "#ff4d8d",
      coverSource: null,
      hidden: false,
      heroFile: null,
      logoFile: null,
      manualFields: [],
    },
    installation: {
      id: "i-neon",
      rootPath: "D:\\Games\\Neon Drift",
      exePath: "D:\\Games\\Neon Drift\\NeonDrift.exe",
      workingDir: "D:\\Games\\Neon Drift",
      args: "",
      status: "installed",
      candidates: [],
      manualFields: [],
      exeSize: 6_100_000_000,
      installSizeBytes: 6_550_000_000,
      version: "0.9.14",
    },
    stats: { totalSec: 40_320, sessionCount: 24, lastPlayed: daysAgo(2) },
    sessions: [
      session("s-n1", 2, 2_280),
      session("s-n2", 4, 3_840),
      session("s-n3", 6, 3_060),
    ],
    needsChoice: false,
    collections: [],
  },
  steel: {
    game: {
      id: "steel",
      title: "Стальная Тень",
      description:
        "Пошаговая тактика в городе, где каждый фонарь — чей-то глаз. Пять оперативников, один выход, никаких сохранений внутри миссии.",
      notes: "Миссия 9: не убивать охрану. Папку, похоже, перенесли на внешний диск.",
      developer: "Кузница",
      releaseYear: 2022,
      tags: ["Тактика", "Стелс", "Пошаговая"],
      coverFile: null,
      backdropFile: null,
      accent: "#d05a5a",
      coverSource: null,
      hidden: false,
      heroFile: null,
      logoFile: null,
      manualFields: [],
    },
    installation: {
      id: "i-steel",
      rootPath: "D:\\Games\\Стальная Тень",
      exePath: "D:\\Games\\Стальная Тень\\SteelShade.exe",
      workingDir: "D:\\Games\\Стальная Тень",
      args: "",
      status: "missing",
      candidates: [],
      manualFields: [],
      exeSize: 12_700_000_000,
      installSizeBytes: 13_650_000_000,
      version: "2.0.1",
    },
    stats: { totalSec: 65_880, sessionCount: 31, lastPlayed: daysAgo(21) },
    sessions: [
      session("s-st1", 21, 8_040),
      session("s-st2", 24, 3_780),
      session("s-st3", 27, 9_420),
    ],
    needsChoice: false,
    collections: [],
  },
  driftwood: {
    game: {
      id: "driftwood",
      title: "Driftwood",
      description:
        "Медленная игра про сбор дерева на берегу. Никаких врагов, только прилив, чайки и лодка, которую надо починить.",
      notes: "Доплыть до маяка. Не забыть включить звук.",
      developer: "Slow Tide",
      releaseYear: 2023,
      tags: ["Приключение", "Море", "Медитация"],
      coverFile: null,
      backdropFile: null,
      accent: "#6fae8a",
      coverSource: null,
      hidden: false,
      heroFile: null,
      logoFile: null,
      manualFields: [],
    },
    installation: {
      id: "i-drift",
      rootPath: "D:\\Games\\Driftwood",
      exePath: "D:\\Games\\Driftwood\\Driftwood.exe",
      workingDir: "D:\\Games\\Driftwood",
      args: "",
      status: "installed",
      candidates: [],
      manualFields: [],
      exeSize: 2_800_000_000,
      installSizeBytes: 3_010_000_000,
      version: "1.0.6",
    },
    stats: { totalSec: 24_480, sessionCount: 14, lastPlayed: daysAgo(5) },
    sessions: [session("s-d1", 5, 3_240), session("s-d2", 8, 4_320)],
    needsChoice: false,
    collections: [],
  },
  signal: {
    game: {
      id: "signal",
      title: "Signal Lost",
      description:
        "Радиостанция в лесу, которая принимает передачи из 1987 года. Ходить, слушать, не отвечать.",
      notes: "Диск E: отключён. Вернуть, когда будет настроение.",
      developer: "Empty Channel",
      releaseYear: 2021,
      tags: ["Хоррор", "Квест", "Атмосфера"],
      coverFile: null,
      backdropFile: null,
      accent: "#7d8cff",
      coverSource: null,
      hidden: false,
      heroFile: null,
      logoFile: null,
      manualFields: [],
    },
    installation: {
      id: "i-signal",
      rootPath: "E:\\Old\\Signal Lost",
      exePath: "E:\\Old\\Signal Lost\\SignalLost.exe",
      workingDir: "E:\\Old\\Signal Lost",
      args: "",
      status: "missing",
      candidates: [],
      manualFields: [],
      exeSize: 4_300_000_000,
      installSizeBytes: 4_580_000_000,
      version: "1.4.0",
    },
    stats: { totalSec: 12_240, sessionCount: 9, lastPlayed: daysAgo(31) },
    sessions: [session("s-sl1", 31, 2_460), session("s-sl2", 34, 3_960)],
    needsChoice: false,
    collections: [],
  },
  snow: {
    game: {
      id: "snow",
      title: "Тёплый Снег",
      description:
        "Три вечера в посёлке, где все всё знают. Разговоры, чай, снег за окном и решение, которое всё равно придётся принять.",
      notes: "Не читать подсказки. Пройти без гайда.",
      developer: "Дом",
      releaseYear: 2024,
      tags: ["Визуальная новелла", "Зима", "История"],
      coverFile: null,
      backdropFile: null,
      accent: "#e0b1a4",
      coverSource: null,
      hidden: false,
      heroFile: null,
      logoFile: null,
      manualFields: [],
    },
    installation: {
      id: "i-snow",
      rootPath: "D:\\Games\\Тёплый Снег",
      exePath: "D:\\Games\\Тёплый Снег\\WarmSnow.exe",
      workingDir: "D:\\Games\\Тёплый Снег",
      args: "",
      status: "installed",
      candidates: [],
      manualFields: [],
      exeSize: 1_100_000_000,
      installSizeBytes: 1_230_000_000,
      version: "1.0.0",
    },
    stats: { totalSec: 5_760, sessionCount: 3, lastPlayed: daysAgo(14) },
    sessions: [session("s-sn1", 14, 3_120)],
    needsChoice: false,
    collections: [],
  },
};

let settings: Settings = {
  rootPath: "D:\\Games",
  afterLaunch: "close",
  returnAfterGame: true,
  downloadCovers: null,
  showHidden: false,
  steamgriddbEnabled: false,
  steamgriddbApiKey: null,
  dataDir: "%LOCALAPPDATA%\\EntropyData",
  dbPath: "%LOCALAPPDATA%\\EntropyData\\library.db",
  appVersion: "0.1.0",
};

let mockCollections: Collection[] = [];

const listeners = {
  scan: [] as Array<(event: ScanProgress) => void>,
  done: [] as Array<(summary: ScanSummary) => void>,
  error: [] as Array<(message: string) => void>,
  size: [] as Array<(event: GameSizeEvent) => void>,
  covers: [] as Array<(event: CoversProgress) => void>,
  coverUpdated: [] as Array<(event: CoverUpdated) => void>,
  coversDone: [] as Array<(summary: CoversSummary) => void>,
};

function toCard(page: GamePage): GameCard {
  return {
    id: page.game.id,
    title: page.game.title,
    coverFile: page.game.coverFile,
    accent: page.game.accent,
    totalSec: page.stats.totalSec,
    sessionCount: page.stats.sessionCount,
    lastPlayed: page.stats.lastPlayed,
    backdropFile: page.game.backdropFile,
    heroFile: page.game.heroFile,
    logoFile: page.game.logoFile,
    addedAt: daysAgo(40),
    status: page.installation?.status ?? "missing",
    hidden: page.game.hidden,
    tags: page.game.tags,
    collectionIds: [],
  };
}

function statsPage(periodDays: number | null): StatsPage {
  const cutoff = periodDays
    ? Date.now() - periodDays * 86_400_000
    : Number.NEGATIVE_INFINITY;
  const entries = Object.values(pages);
  const counted = entries.flatMap((page) =>
    page.sessions
      .filter(
        (item) =>
          ["ended", "crashed", "interrupted"].includes(item.status) &&
          new Date(item.startedAt).getTime() >= cutoff,
      )
      .map((item) => ({ page, item })),
  );
  const totalSec = counted.reduce((sum, { item }) => sum + item.durationSec, 0);
  const top = [...entries]
    .map((page) => ({
      id: page.game.id,
      title: page.game.title,
      totalSec: page.sessions.reduce((sum, item) => sum + item.durationSec, 0),
    }))
    .sort((left, right) => right.totalSec - left.totalSec)
    .slice(0, 5);
  const recent = counted
    .sort(
      (left, right) =>
        new Date(right.item.startedAt).getTime() -
        new Date(left.item.startedAt).getTime(),
    )
    .slice(0, 10)
    .map(({ page, item }) => ({
      gameId: page.game.id,
      gameTitle: page.game.title,
      startedAt: item.startedAt,
      durationSec: item.durationSec,
      status: item.status,
    }));
  return {
    totalSec,
    gamesPlayed: new Set(counted.map(({ page }) => page.game.id)).size,
    sessionCount: counted.length,
    averageSec: counted.length ? Math.round(totalSec / counted.length) : 0,
    top,
    recent,
  };
}

export const mockApi = {
  async getSettings(): Promise<Settings> {
    const forceOnboarding =
      new URLSearchParams(window.location.search).get("onboarding") === "1";
    return { ...settings, rootPath: forceOnboarding ? null : settings.rootPath };
  },
  async setSettings(patch: SettingsPatch): Promise<Settings> {
    settings = { ...settings, ...patch };
    return { ...settings };
  },
  async listGames(): Promise<GameCard[]> {
    return Object.values(pages).map(toCard);
  },
  async listCollections(): Promise<Collection[]> {
    return mockCollections.map((collection) => ({ ...collection }));
  },
  async createCollection(name: string): Promise<Collection> {
    const collection = { id: `c-${mockCollections.length + 1}`, name, count: 0 };
    mockCollections = [...mockCollections, collection];
    return collection;
  },
  async renameCollection(id: string, name: string): Promise<Collection> {
    mockCollections = mockCollections.map((collection) =>
      collection.id === id ? { ...collection, name } : collection,
    );
    return mockCollections.find((collection) => collection.id === id)!;
  },
  async deleteCollection(id: string): Promise<void> {
    mockCollections = mockCollections.filter((collection) => collection.id !== id);
  },
  async setGameCollections(id: string, _collectionIds: string[]): Promise<GamePage> {
    return this.getGame(id);
  },
  async getGame(id: string): Promise<GamePage> {
    const page = pages[id];
    if (!page) throw { code: "not_found", message: "game does not exist" };
    return structuredClone(page);
  },
  async updateGame(id: string, patch: UpdateGamePatch): Promise<GamePage> {
    const page = pages[id];
    if (!page) throw { code: "not_found", message: "game does not exist" };
    if (patch.title !== undefined) page.game.title = patch.title;
    if (patch.description !== undefined) page.game.description = patch.description;
    if (patch.notes !== undefined) page.game.notes = patch.notes;
    if (patch.tags !== undefined) page.game.tags = patch.tags;
    if (patch.args !== undefined && page.installation) {
      page.installation.args = patch.args;
    }
    if (patch.workingDir !== undefined && page.installation) {
      page.installation.workingDir = patch.workingDir;
    }
    if (patch.hidden !== undefined) page.game.hidden = patch.hidden;
    return structuredClone(page);
  },
  async setGameCover(id: string): Promise<GamePage> {
    return this.getGame(id);
  },
  async chooseExe(id: string, path: string): Promise<GamePage> {
    const page = pages[id];
    if (page.installation) {
      page.installation.status = "installed";
      page.installation.exePath = path;
      page.installation.workingDir = path.replace(/[\\/][^\\/]+$/, "");
      page.needsChoice = false;
    }
    return structuredClone(page);
  },
  async relinkGame(id: string, exe: string): Promise<GamePage> {
    return this.chooseExe(id, exe);
  },
  async deleteGame(id: string): Promise<void> {
    delete pages[id];
  },
  async getStats(periodDays: number | null): Promise<StatsPage> {
    return statsPage(periodDays);
  },
  async scanLibrary(): Promise<void> {
    let checked = 0;
    const timer = setInterval(() => {
      checked += 1;
      listeners.scan.forEach((listener) =>
        listener({ phase: "rank", checked, found: 6, total: 6 }),
      );
      if (checked >= 6) {
        clearInterval(timer);
        listeners.done.forEach((listener) =>
          listener({ added: 0, updated: 6, missing: 2, needsChoice: 0, errors: [] }),
        );
      }
    }, 120);
  },
  async refreshCovers(): Promise<void> {
    listeners.covers.forEach((listener) => listener({ done: 0, total: 0 }));
    listeners.coversDone.forEach((listener) =>
      listener({ updated: 0, skipped: 0, failed: 0 }),
    );
  },
  async refreshCover(_id: string): Promise<void> {},
  async launchGame(_id: string): Promise<LaunchResult> {
    return { status: "running", sessionId: "mock-session", error: null };
  },
  async launchUntracked(_id: string): Promise<void> {},
  async makeBackup(): Promise<string> {
    return "%LOCALAPPDATA%\\EntropyData\\backups\\library-mock.db";
  },
  async initialRoute(): Promise<InitialRoute> {
    return { gameId: null, error: null, launch: false, adminRestart: false };
  },
  async restartElevated(): Promise<void> {},
  async refreshInstallSize(id: string): Promise<void> {
    const bytes = pages[id]?.installation?.installSizeBytes ?? null;
    listeners.size.forEach((listener) => listener({ gameId: id, bytes }));
  },
  async openDataFolder(): Promise<void> {},
  async openGameFolder(_id: string): Promise<void> {},
  async openLogs(): Promise<void> {},
  async pickRootFolder(): Promise<string | null> {
    return "D:\\Games";
  },
  async pickImage(): Promise<string | null> {
    return null;
  },
  async pickExe(): Promise<string | null> {
    return "D:\\Games\\Ashen Vale\\AshenVale.exe";
  },
  async uiReady(): Promise<void> {},
  async onScanProgress(listener: (event: ScanProgress) => void): Promise<() => void> {
    listeners.scan.push(listener);
    return () => {
      listeners.scan = listeners.scan.filter((item) => item !== listener);
    };
  },
  async onScanDone(listener: (summary: ScanSummary) => void): Promise<() => void> {
    listeners.done.push(listener);
    return () => {
      listeners.done = listeners.done.filter((item) => item !== listener);
    };
  },
  async onScanError(listener: (message: string) => void): Promise<() => void> {
    listeners.error.push(listener);
    return () => {
      listeners.error = listeners.error.filter((item) => item !== listener);
    };
  },
  async onGameSize(listener: (event: GameSizeEvent) => void): Promise<() => void> {
    listeners.size.push(listener);
    return () => {
      listeners.size = listeners.size.filter((item) => item !== listener);
    };
  },
  async onCoversProgress(
    listener: (event: CoversProgress) => void,
  ): Promise<() => void> {
    listeners.covers.push(listener);
    return () => {
      listeners.covers = listeners.covers.filter((item) => item !== listener);
    };
  },
  async onCoverUpdated(
    listener: (event: CoverUpdated) => void,
  ): Promise<() => void> {
    listeners.coverUpdated.push(listener);
    return () => {
      listeners.coverUpdated = listeners.coverUpdated.filter(
        (item) => item !== listener,
      );
    };
  },
  async onCoversDone(
    listener: (summary: CoversSummary) => void,
  ): Promise<() => void> {
    listeners.coversDone.push(listener);
    return () => {
      listeners.coversDone = listeners.coversDone.filter(
        (item) => item !== listener,
      );
    };
  },
  async onOpenGame(_listener: (gameId: string) => void): Promise<() => void> {
    return () => undefined;
  },
};
