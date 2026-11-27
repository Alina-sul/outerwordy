import { onSynced } from "$lib/api";
import { applyHash } from "$lib/browserHash";
import {
  COACH_REFRESH_MS,
  FIELD_REFRESH_MS,
  GITHUB_REFRESH_MS,
  UPDATE_CHECK_MS,
} from "$lib/constants";
import { alerts } from "$lib/stores/alerts.svelte";
import { coach } from "$lib/stores/coach.svelte";
import { field } from "$lib/stores/field.svelte";
import { terms } from "$lib/stores/terms.svelte";
import { AGENTS_REFRESH_MS } from "$lib/terminal/constants";
import { selfTest } from "$lib/terminal/selftest";

/**
 * Loads the field and keeps it fresh while the window lives: on a timer, when the window gains
 * focus, and after each background sync. Returns the function that stops all of it.
 */
export function startBackground(): () => void {
  void field
    .load()
    .then(applyHash)
    // The self-test needs the projects, not GitHub: with many repos that refresh takes minutes.
    .then(() => Promise.all([field.refreshGithub(), selfTest()]));
  void field.checkUpdate();
  alerts.start();
  void terms.watch();
  void terms.loadAgents();
  void coach.load();

  const timers = [
    setInterval(() => field.load(), FIELD_REFRESH_MS),
    setInterval(() => field.refreshGithub(), GITHUB_REFRESH_MS),
    setInterval(() => field.checkUpdate(), UPDATE_CHECK_MS),
    setInterval(() => coach.load(), COACH_REFRESH_MS),
    setInterval(() => terms.loadAgents(), AGENTS_REFRESH_MS),
  ];
  const onFocus = () => field.load();
  window.addEventListener("focus", onFocus);

  let stopped = false;
  let unlisten = () => {};
  void onSynced((report) => field.synced(report)).then((stop) => {
    // The listener can arrive after the window is already gone.
    if (stopped) stop();
    else unlisten = stop;
  });

  return () => {
    stopped = true;
    timers.forEach(clearInterval);
    window.removeEventListener("focus", onFocus);
    unlisten();
  };
}
