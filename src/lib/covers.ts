export function coverSourceLabel(source: string | null): string | null {
  switch (source) {
    case "steam_cdn":
    case "steam_cache":
      return "Steam";
    case "steamgriddb":
      return "SteamGridDB";
    case "local":
      return "Локальный файл";
    case "artbook":
      return "Артбук";
    case "icon":
      return "Иконка";
    case "generated":
      return "Заглушка";
    case "manual":
      return "Вручную";
    default:
      return null;
  }
}
