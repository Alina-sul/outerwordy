import { en, type Key } from "./en";

export type { Key };

/**
 * The window is English only (decided 2026-11-25); the core reports the language as "en" whatever
 * an older config says. Strings still go through `t`, so they all live in one file.
 */
class I18nStore {
  t(key: Key, params?: Record<string, string | number>): string {
    let s: string = en[key];
    if (params) for (const [k, v] of Object.entries(params)) s = s.replaceAll(`{${k}}`, String(v));
    return s;
  }
}

export const i18n = new I18nStore();

export const t = (key: Key, params?: Record<string, string | number>): string =>
  i18n.t(key, params);
