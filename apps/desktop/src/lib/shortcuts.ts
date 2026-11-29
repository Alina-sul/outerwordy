import { TEXT_STEP } from "$lib/constants";
import { field } from "$lib/stores/field.svelte";
import { nav, NUMBERED_SCREENS } from "$lib/stores/nav.svelte";
import { terms } from "$lib/stores/terms.svelte";

function typing(e: KeyboardEvent): HTMLElement | null {
  const el = e.target instanceof HTMLElement ? e.target : null;
  return el && ["INPUT", "TEXTAREA", "SELECT"].includes(el.tagName) ? el : null;
}

/** ⌃Tab cycles recent projects; ⌘[ and ⌘] walk the history. They work while typing too. */
function travel(e: KeyboardEvent): boolean {
  if (e.ctrlKey && e.key === "Tab") nav.cycleRecent(e.shiftKey ? -1 : 1);
  else if (e.metaKey && e.code === "BracketLeft") nav.back();
  else if (e.metaKey && e.code === "BracketRight") nav.forward();
  else return false;
  return true;
}

/** ⌘J: the next session that is waiting for the person. */
function nextWaiting(): void {
  const term = terms.nextWaiting();
  if (!term) return;
  terms.focus(term.id);
  nav.go("sessions");
}

/** The ⌘ shortcuts that open a screen or a sheet. */
function command(e: KeyboardEvent): boolean {
  const key = e.key.toLowerCase();
  const screen = NUMBERED_SCREENS[Number(key) - 1];
  const open = field.open;
  if (screen) nav.go(screen);
  else if (key === "l") nav.go("list");
  else if (key === "r") nav.go("review");
  else if (key === ",") nav.go("settings");
  else if (key === "k") nav.overlay = "jump";
  else if (key === "n") nav.overlay = "new";
  else if (key === "j") nextWaiting();
  else if (key === "\\") nav.toggleRail();
  else if (key === "enter" && open)
    void field.continueInTerminal(open.project.id, open.sessions[0]?.id);
  else return false;
  return true;
}

/**
 * ⌘+ and ⌘− zoom the whole window, ⌘0 puts it back. Heard before anything else gets the key, so
 * they work inside the terminal too.
 */
export function handleZoom(e: KeyboardEvent): void {
  if (!e.metaKey) return;
  if (e.key === "=" || e.key === "+") field.zoomBy(TEXT_STEP);
  else if (e.key === "-") field.zoomBy(-TEXT_STEP);
  else if (e.key === "0") void field.zoomTo(1);
  else return;
  e.preventDefault();
  e.stopPropagation();
}

/** The window's keyboard shortcuts. Screens with their own keys listen for themselves. */
export function handleKey(e: KeyboardEvent): void {
  const input = typing(e);
  if (e.key === "Escape") {
    // Esc first leaves the thing being typed in, so an edit is never lost to a page change.
    if (input && !nav.overlay && !nav.sheet) input.blur();
    else nav.dismiss();
    return;
  }
  if (travel(e)) {
    e.preventDefault();
    return;
  }
  const meta = e.metaKey || e.ctrlKey;
  if (!meta) return;
  if (input) {
    if (e.key === "Enter" && nav.overlay === "paste")
      document.querySelector<HTMLButtonElement>(".sheet .btn")?.click();
    return;
  }
  if (e.key.toLowerCase() === "v") {
    // No preventDefault: the paste event that follows lands in the sheet's textarea.
    nav.overlay = "paste";
    return;
  }
  if (command(e)) e.preventDefault();
}
