import type { Terminal } from "@xterm/xterm";
import { WebLinksAddon } from "@xterm/addon-web-links";
import { openUrl } from "@tauri-apps/plugin-opener";
import { getCurrentWebview } from "@tauri-apps/api/webview";
import { clipboardRead, clipboardWrite, imageSave } from "$lib/terminal/api";

const native = "__TAURI_INTERNALS__" in window;

/** The clipboard image types Claude reads, by the extension `image_save` accepts. */
const IMAGE_EXT: Record<string, string> = {
  "image/png": "png",
  "image/jpeg": "jpg",
  "image/gif": "gif",
  "image/webp": "webp",
};

/** A path as a shell would accept it typed, the way Terminal.app writes a dropped file. */
const quotePath = (path: string) => path.replace(/([^A-Za-z0-9_./~@+-])/g, "\\$1");

/**
 * Opens links in the browser: plain URLs on screen and OSC 8 hyperlinks alike. The webview would
 * otherwise swallow the click.
 * @param term the terminal whose links open
 */
export function openLinks(term: Terminal): void {
  const open = (_e: MouseEvent, uri: string) => void openUrl(uri);
  term.loadAddon(new WebLinksAddon(open));
  term.options.linkHandler = { activate: open, allowNonHttpProtocols: false };
}

/** OSC 52: a program in the terminal setting the clipboard. */
const OSC_CLIPBOARD = 52;

/** Decodes an OSC 52 payload (`c;<base64>`) as UTF-8 text, or null for a query or bad data. */
function clipboardPayload(data: string): string | null {
  const encoded = data.slice(data.indexOf(";") + 1);
  if (!encoded || encoded === "?") return null;
  try {
    const bytes = Uint8Array.from(atob(encoded), (c) => c.charCodeAt(0));
    return new TextDecoder().decode(bytes);
  } catch {
    return null;
  }
}

/** ⌘V through the app: text as typed-in paste, an image as a path Claude Code attaches. */
async function pasteClipboard(term: Terminal): Promise<void> {
  const clip = await clipboardRead();
  if (clip.kind === "text") term.paste(clip.text);
  else if (clip.kind === "image") term.paste(`${quotePath(clip.path)} `);
}

/**
 * ⌘C and ⌘V in the terminal. The webview's own Copy finds nothing in xterm's drawn selection and
 * its Paste does not reliably reach the terminal, so in the app both go through the Mac's
 * clipboard directly. Claude Code's copy, sent as OSC 52, reaches the clipboard too, and
 * Option-drag selects even while Claude is listening to the mouse. ⌘A copies Claude's latest
 * answer instead of selecting the screen, which in a Claude session is mostly scrollback.
 * @param term the terminal to copy from and paste into
 * @param copyAnswer what ⌘A does
 */
export function clipboardKeys(term: Terminal, copyAnswer: () => void): void {
  term.options.macOptionClickForcesSelection = true;
  term.attachCustomKeyEventHandler((e) => {
    if (e.type !== "keydown" || !e.metaKey || e.altKey || e.ctrlKey) return true;
    const key = e.key.toLowerCase();
    if (key === "c" && term.hasSelection()) void clipboardWrite(term.getSelection());
    else if (key === "v" && native) void pasteClipboard(term);
    else if (key === "a") copyAnswer();
    else return true;
    e.preventDefault();
    return false;
  });
  term.parser.registerOscHandler(OSC_CLIPBOARD, (data) => {
    const text = clipboardPayload(data);
    if (text) void clipboardWrite(text);
    return true;
  });
}

/**
 * Paste from the Edit menu with an image on the clipboard saves it and pastes its path, which
 * Claude Code attaches as an image. Text pastes are left to the terminal; ⌘V is `clipboardKeys`.
 * @param host the element around the terminal
 * @param term the terminal the path goes into
 * @returns stops listening
 */
export function pasteImages(host: HTMLElement, term: Terminal): () => void {
  const onPaste = (e: ClipboardEvent) => {
    const file = [...(e.clipboardData?.files ?? [])].find((f) => IMAGE_EXT[f.type]);
    const ext = file && IMAGE_EXT[file.type];
    if (!file || !ext) return;
    e.preventDefault();
    e.stopPropagation();
    void file
      .arrayBuffer()
      .then((buf) => imageSave(new Uint8Array(buf), ext))
      .then((path) => term.paste(`${quotePath(path)} `));
  };
  // Capture: xterm's own textarea handles paste and would paste nothing for an image.
  host.addEventListener("paste", onPaste, true);
  return () => host.removeEventListener("paste", onPaste, true);
}

/**
 * Files dropped on the window go into the terminal as paths, so Claude can read them (and
 * attaches images). The window has a single terminal on screen, so no hit test is needed.
 * @param term the terminal the paths go into
 * @returns stops listening
 */
export function dropFiles(term: Terminal): () => void {
  if (!native) return () => {};
  let stopped = false;
  let unlisten = () => {};
  void getCurrentWebview()
    .onDragDropEvent(({ payload }) => {
      if (payload.type !== "drop" || payload.paths.length === 0) return;
      term.paste(`${payload.paths.map(quotePath).join(" ")} `);
      term.focus();
    })
    .then((stop) => {
      if (stopped) stop();
      else unlisten = stop;
    });
  return () => {
    stopped = true;
    unlisten();
  };
}
