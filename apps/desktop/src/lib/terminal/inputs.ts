import type { Terminal } from "@xterm/xterm";
import { WebLinksAddon } from "@xterm/addon-web-links";
import { openUrl } from "@tauri-apps/plugin-opener";
import { getCurrentWebview } from "@tauri-apps/api/webview";
import { clipboardWrite, imageSave } from "$lib/terminal/api";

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

/**
 * Copying out of the terminal. ⌘C copies the selection (the webview's own Copy finds nothing to
 * copy in xterm's drawn selection), and Claude Code's copy, sent as OSC 52, reaches the
 * clipboard too. Option-drag selects even while Claude is listening to the mouse.
 * @param term the terminal to copy from
 */
export function copyText(term: Terminal): void {
  term.options.macOptionClickForcesSelection = true;
  term.attachCustomKeyEventHandler((e) => {
    const copy = e.type === "keydown" && e.metaKey && e.key.toLowerCase() === "c";
    if (!copy || !term.hasSelection()) return true;
    e.preventDefault();
    void clipboardWrite(term.getSelection());
    return false;
  });
  term.parser.registerOscHandler(OSC_CLIPBOARD, (data) => {
    const text = clipboardPayload(data);
    if (text) void clipboardWrite(text);
    return true;
  });
}

/**
 * ⌘V with an image on the clipboard saves it and pastes its path, which Claude Code attaches as
 * an image. Text pastes are left to the terminal.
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
