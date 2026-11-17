export type InstallationStatus = "installed" | "missing" | "needsChoice";
export type AfterLaunch = "close" | "keep";

export interface GameCard {
  id: string;
  title: string;
  coverFile: string | null;
  accent: string | null;
  totalSec: number;
  sessionCount: number;
  lastPlayed: string | null;
  addedAt: string;
  status: InstallationStatus;
  hidden: boolean;
}

export interface GameDto {
  id: string;
  title: string;
  description: string;
  notes: string;
  developer: string | null;
  releaseYear: number | null;
  tags: string[];
  coverFile: string | null;
  backdropFile: string | null;
  accent: string | null;
  coverSource: string | null;
  manualFields: string[];
  hidden: boolean;
}

export interface Candidate {
  path: string;
  score: number;
  productName: string | null;
  size: number;
}

export interface InstallationDto {
  id: string;
  rootPath: string;
  exePath: string;
  workingDir: string;
  args: string;
  status: InstallationStatus;
  candidates: Candidate[];
  manualFields: string[];
  exeSize: number | null;
  installSizeBytes: number | null;
  version: string | null;
}

export interface StatsDto {
  totalSec: number;
  sessionCount: number;
  lastPlayed: string | null;
}

export interface SessionDto {
  id: string;
  startedAt: string;
  endedAt: string | null;
  durationSec: number;
  exitCode: number | null;
  status: string;
  error: string | null;
}

export interface GamePage {
  game: GameDto;
  installation: InstallationDto | null;
  stats: StatsDto;
  sessions: SessionDto[];
  needsChoice: boolean;
}

export interface Settings {
  rootPath: string | null;
  afterLaunch: AfterLaunch;
  returnAfterGame: boolean;
  downloadCovers: boolean | null;
  showHidden: boolean;
  dataDir: string;
  dbPath: string;
  appVersion: string;
}

export interface SettingsPatch {
  rootPath?: string;
  afterLaunch?: AfterLaunch;
  returnAfterGame?: boolean;
  downloadCovers?: boolean;
  showHidden?: boolean;
}

export interface UpdateGamePatch {
  title?: string;
  description?: string;
  notes?: string;
  tags?: string[];
  args?: string;
  workingDir?: string;
  hidden?: boolean;
}

export interface TopGame {
  id: string;
  title: string;
  totalSec: number;
}

export interface RecentSession {
  gameId: string;
  gameTitle: string;
  startedAt: string;
  durationSec: number;
  status: string;
}

export interface StatsPage {
  totalSec: number;
  gamesPlayed: number;
  sessionCount: number;
  averageSec: number;
  top: TopGame[];
  recent: RecentSession[];
}

export interface ScanProgress {
  phase: string;
  checked: number;
  found: number;
  total: number | null;
}

export interface ScanSummary {
  added: number;
  updated: number;
  missing: number;
  needsChoice: number;
  errors: string[];
}

export interface CoversProgress {
  done: number;
  total: number;
}

export interface CoverUpdated {
  gameId: string;
  coverFile: string | null;
  backdropFile: string | null;
  accent: string | null;
  source: string;
}

export interface CoversSummary {
  updated: number;
  skipped: number;
  failed: number;
}

export interface LaunchResult {
  status: "running" | "failed" | "timeout";
  sessionId: string;
  error?: string | null;
}

export interface InitialRoute {
  gameId?: string | null;
  error?: string | null;
  launch?: boolean;
  adminRestart?: boolean;
}

export interface GameSizeEvent {
  gameId: string;
  bytes: number | null;
}
