import type { Lang } from "./types";

/** "12m", "3d", "Nov 14": short enough for a chip, in the current language. */
export function ago(iso: string | undefined, lang: Lang, now = Date.now()): string {
  if (!iso) return "";
  const t = new Date(iso).getTime();
  const m = Math.max(0, Math.round((now - t) / 60000));
  if (m < 60) return lang === "he" ? `${m} דק׳` : `${m}m`;
  const h = Math.round(m / 60);
  if (h < 24) return lang === "he" ? `${h} שע׳` : `${h}h`;
  const d = Math.round(h / 24);
  if (d < 30) return lang === "he" ? `${d} ימים` : `${d}d`;
  return new Date(iso).toLocaleDateString(lang === "he" ? "he-IL" : "en-US", {
    month: "short",
    day: "numeric",
  });
}

export function shortDate(iso: string | undefined, lang: Lang): string {
  if (!iso) return "";
  return new Date(iso).toLocaleDateString(lang === "he" ? "he-IL" : "en-US", {
    month: "short",
    day: "numeric",
  });
}

export function monthYear(iso: string | undefined, lang: Lang): string {
  if (!iso) return "";
  return new Date(iso).toLocaleDateString(lang === "he" ? "he-IL" : "en-US", {
    month: "short",
    year: "numeric",
  });
}

/** First letter of a GitHub login, for the tiny pixel avatar. */
export const initial = (login: string) => (login[0] ?? "?").toUpperCase();

export const shortId = (id: string) => `${id.slice(0, 4)}…${id.slice(-2)}`;
