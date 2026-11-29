import { t } from "$lib/i18n/index.svelte";
import { terms } from "$lib/stores/terms.svelte";
import * as api from "$lib/terminal/api";
import { AUTH_COMMANDS, SHELL_READY_MS, type AuthAction } from "$lib/terminal/constants";
import type { UsageView } from "$lib/terminal/types";

/** The signed-in Claude account and the plan limits, read every so often. */
class UsageStore {
  view = $state<UsageView>({ account: null, limits: null });

  /** Reads them again. A failed read keeps the last one. */
  async load(): Promise<void> {
    try {
      this.view = await api.usageRead();
    } catch {
      // Claude could not be asked this time; the next read tries again.
    }
  }

  /**
   * Signs in, out, or both in a shell on screen, where Claude's own login shows its link and
   * code. The next read picks up the new account; sessions open now keep the old login until
   * they are started again.
   */
  async auth(action: AuthAction): Promise<void> {
    const shell = await terms.start("", "shell", { prompt: t(`usage.auth.${action}.goal`) });
    if (!shell) return;
    terms.focus(shell.id);
    await new Promise((resolve) => setTimeout(resolve, SHELL_READY_MS));
    await terms.say(shell.id, AUTH_COMMANDS[action]);
  }
}

export const usage = new UsageStore();
