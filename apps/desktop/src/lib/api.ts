import { invoke } from "@tauri-apps/api/core";
import * as mock from "./mock";
import type { ApplyResult, Config, Field, Patch, Preview, ReviewItem, SyncReport } from "./types";

export const SCHEMA = "outerwordy/v1";

/** Outside the Tauri shell (plain `pnpm dev` in a browser) the API serves sample data. */
const native = "__TAURI_INTERNALS__" in window;

export const loadField = () => (native ? invoke<Field>("load_field") : mock.loadField());
export const previewText = (text: string) =>
  native ? invoke<Preview>("preview", { text }) : mock.previewText(text);
export const applyText = (text: string, via = "app") =>
  native ? invoke<ApplyResult>("apply", { text, via }) : mock.applyText(text);
export const syncNow = () => (native ? invoke<SyncReport>("sync") : mock.syncNow());
export const continueInTerminal = (id: string, session?: string) =>
  native
    ? invoke<void>("continue_in_terminal", { id, session: session ?? null })
    : mock.continueInTerminal();
export const saveConfig = (config: Config) =>
  native ? invoke<Config>("save_config", { config }) : mock.saveConfig(config);
export const loadReview = () => (native ? invoke<ReviewItem[]>("review") : mock.loadReview());

/** Every edit the window makes goes through the same envelope as a ChatGPT paste. */
export function envelope(id: string, patch: Patch, op: "upsert" | "archive" = "upsert"): string {
  return JSON.stringify({ schema: SCHEMA, op, project: { id, ...patch } });
}

export const patchProject = (id: string, patch: Patch) => applyText(envelope(id, patch));
export const archiveProject = (id: string) => applyText(envelope(id, {}, "archive"));
