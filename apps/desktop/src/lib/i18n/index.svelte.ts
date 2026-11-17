import type { Lang } from "$lib/types";
import { en, type Key } from "./en";
import { he } from "./he";

export type { Key };

const dicts: Record<Lang, Record<Key, string>> = { en, he };

class I18nStore {
  lang = $state<Lang>("en");

  get dir(): "ltr" | "rtl" {
    return this.lang === "he" ? "rtl" : "ltr";
  }

  /** Applies a language to the document immediately. Persisting is the settings store's job. */
  set(lang: Lang): void {
    this.lang = lang;
    document.documentElement.lang = lang;
    document.documentElement.dir = this.dir;
  }

  t(key: Key, params?: Record<string, string | number>): string {
    let s: string = dicts[this.lang][key];
    if (params) for (const [k, v] of Object.entries(params)) s = s.replaceAll(`{${k}}`, String(v));
    return s;
  }
}

export const i18n = new I18nStore();

/** Reactive: re-evaluates wherever it is read when the language changes. */
export const t = (key: Key, params?: Record<string, string | number>): string =>
  i18n.t(key, params);
