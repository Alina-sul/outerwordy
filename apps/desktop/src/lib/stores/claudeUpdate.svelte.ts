import * as api from "$lib/api";
import { i18n } from "$lib/i18n/index.svelte";
import { field } from "$lib/stores/field.svelte";
import type { ClaudeUpdate } from "$lib/types";

/** A newer Claude Code on Homebrew, offered in the top bar beside Outerwordy's own update. */
class ClaudeUpdateStore {
  available = $state<ClaudeUpdate | null>(null);
  upgrading = $state(false);

  /** Quiet on failure, like the app's own update check. */
  async check(): Promise<void> {
    try {
      this.available = await api.checkClaudeUpdate();
    } catch {
      this.available = null;
    }
  }

  /** Runs `brew upgrade`; open sessions keep their version, new ones get the upgrade. */
  async install(): Promise<void> {
    if (!this.available || this.upgrading) return;
    this.upgrading = true;
    const { latest } = this.available;
    try {
      await api.applyClaudeUpdate();
      this.available = null;
      field.say(i18n.t("claudeUpdate.done", { v: latest }));
    } catch (e) {
      field.say(i18n.t("claudeUpdate.failed", { e: String(e) }));
    } finally {
      this.upgrading = false;
    }
  }
}

export const claudeUpdate = new ClaudeUpdateStore();
