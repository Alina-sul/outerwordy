const STORAGE_KEY = "ow.sessions.notToday";

/** Today's date on this Mac, as `YYYY-MM-DD`, so a snooze ends at local midnight. */
function today(): string {
  const now = new Date();
  const pad = (n: number) => String(n).padStart(2, "0");
  return `${now.getFullYear()}-${pad(now.getMonth() + 1)}-${pad(now.getDate())}`;
}

function load(): Record<string, string> {
  try {
    const saved: unknown = JSON.parse(localStorage.getItem(STORAGE_KEY) ?? "{}");
    if (!saved || typeof saved !== "object") return {};
    return Object.fromEntries(
      Object.entries(saved).filter(
        (entry): entry is [string, string] => typeof entry[1] === "string",
      ),
    );
  } catch {
    return {};
  }
}

/**
 * Sessions the person moved out of "Needs you" for the rest of the day. They stop alerting and
 * sit in a collapsed section; the next day, or once the session works again, they come back.
 */
class NotTodayStore {
  /** The day each session was put aside, by term id. */
  private day = $state<Record<string, string>>(load());

  /** Whether this session was put aside today. */
  has(id: string): boolean {
    return this.day[id] === today();
  }

  /** Moves a session out of "Needs you" until tomorrow. */
  put(id: string): void {
    this.save({ ...this.day, [id]: today() });
  }

  /** Brings a session back to "Needs you". */
  back(id: string): void {
    if (!(id in this.day)) return;
    const rest = { ...this.day };
    delete rest[id];
    this.save(rest);
  }

  /** Keeps only today's entries, so old days never pile up in storage. */
  private save(next: Record<string, string>): void {
    const now = today();
    this.day = Object.fromEntries(Object.entries(next).filter(([, d]) => d === now));
    try {
      localStorage.setItem(STORAGE_KEY, JSON.stringify(this.day));
    } catch {
      // Without storage the choice lasts until the window closes.
    }
  }
}

export const notToday = new NotTodayStore();
