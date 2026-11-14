export function initials(title: string): string {
  const words = title
    .trim()
    .split(/\s+/)
    .filter(Boolean);
  if (words.length === 0) return "?";
  if (words.length === 1) {
    return words[0].slice(0, 2).toLocaleUpperCase("ru");
  }
  return `${words[0][0]}${words[1][0]}`.toLocaleUpperCase("ru");
}
