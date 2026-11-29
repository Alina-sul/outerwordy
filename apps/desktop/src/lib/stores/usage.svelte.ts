import * as api from "$lib/terminal/api";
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
}

export const usage = new UsageStore();
