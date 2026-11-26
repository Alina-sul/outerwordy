// The self-test the shell asks for with OUTERWORDY_SELFTEST: open a real shell in a project's
// Session tab, type a sum into it, and look for the answer on the screen. It covers what the
// unit tests cannot: the pty host, the window's channel and the terminal pane together.

import { field } from "$lib/stores/field.svelte";
import { nav } from "$lib/stores/nav.svelte";
import { terms } from "$lib/stores/terms.svelte";
import { selfTestReport, selfTestWanted, termAttach, termDetach } from "./api";
import type { Term } from "./types";

const MARK = "OW_SELFTEST_";
const SETTLE_MS = 1500;
const TIMEOUT_MS = 10_000;
const POLL_MS = 200;

const wait = (ms: number) => new Promise((resolve) => setTimeout(resolve, ms));

/** The text the terminal pane is showing right now. */
const screen = () => document.querySelector(".xterm-rows")?.textContent ?? "";

/** Waits until `read()` holds `text`, or gives up after the timeout. */
async function seen(read: () => string, text: string): Promise<boolean> {
  for (let waited = 0; waited < TIMEOUT_MS; waited += POLL_MS) {
    if (read().includes(text)) return true;
    await wait(POLL_MS);
  }
  return false;
}

async function check(): Promise<string> {
  // A record can point at a folder this Mac no longer has, so take the first that starts.
  let term: Term | null = null;
  const errors: string[] = [];
  for (const view of field.projects.filter((v) => v.project.localPath)) {
    term = await terms.open(view.project.id, "shell");
    if (term) break;
    errors.push(`${view.project.id}: ${terms.error}`);
  }
  if (!term) return `failed: no shell started (${errors.join("; ") || "no local folders"})`;
  const shell = term;
  // Ended on every way out, so a failed run never leaves its shell in the person's sessions.
  try {
    return await probe(shell);
  } finally {
    await terms.end(shell.id);
  }
}

/** Types into the shell and reads the answer back, first as bytes and then off the pane. */
async function probe(term: Term): Promise<string> {
  const answer = `${MARK}42`;
  // First the data alone: what the shell prints must arrive in the window as bytes.
  let received = "";
  // A shell that is still running must never be reported as ended.
  let ended = false;
  const decoder = new TextDecoder();
  await termAttach(term.id, 120, 32, {
    onOutput: (bytes) => (received += decoder.decode(bytes, { stream: true })),
    onExit: () => (ended = true),
  });
  await wait(SETTLE_MS);
  // A burst too big for one small message comes first: large output takes another road into
  // the window, and was once misread there as the session ending.
  await terms.say(term.id, "head -c 9000 /dev/zero | tr '\\0' x; echo");
  const burst = await seen(() => received, "x".repeat(2000));
  // Only the shell's own output holds the sum's answer; the typed line holds the sum.
  await terms.say(term.id, `echo ${MARK}$((6*7))`);
  const arrived = await seen(() => received, answer);
  await termDetach(term.id);
  // Then the pane: opening the Session tab replays the scrollback, answer included.
  nav.openProject(term.project, "session");
  const drawn = arrived && (await seen(screen, answer));
  const pane = document.querySelector(".xterm") ? "mounted" : "missing";
  const covered = document.querySelector(".pane .over") !== null;
  if (!burst) return "failed: a large burst of output did not arrive whole";
  if (ended || covered)
    return `failed: the shell was running but the window ${ended ? "was told" : "shows"} it ended`;
  if (drawn) return "ok: a shell's output arrived and the terminal pane drew it";
  if (arrived)
    return `partly: output arrived, but the pane (${pane}) shows "${screen().slice(-200)}"`;
  return `failed: nothing arrived; got "${received.slice(-200)}"`;
}

/** Runs the self-test when the app was started for it; otherwise does nothing. */
export async function selfTest(): Promise<void> {
  if (!(await selfTestWanted())) return;
  await selfTestReport(await check().catch((e) => `failed: ${String(e)}`));
}
