<script lang="ts">
  import { onMount } from "svelte";
  import { Terminal } from "@xterm/xterm";
  import { FitAddon } from "@xterm/addon-fit";
  import "@xterm/xterm/css/xterm.css";
  import * as api from "$lib/terminal/api";
  import {
    TERMINAL_BACKGROUND,
    TERMINAL_FONT,
    TERMINAL_FONT_SIZE,
    TERMINAL_FOREGROUND,
    TERMINAL_SCROLLBACK,
  } from "$lib/terminal/constants";

  interface Props {
    /** The terminal to show. Change it by keying the component, so each id gets a fresh screen. */
    id: string;
    /** Called once when the program in the terminal ends. */
    onexit?: (code: number) => void;
    /** Called when attaching fails, with the reason. */
    onerror?: (message: string) => void;
  }

  let { id, onexit, onerror }: Props = $props();
  let host: HTMLDivElement;

  onMount(() => {
    const term = new Terminal({
      fontFamily: TERMINAL_FONT,
      fontSize: TERMINAL_FONT_SIZE,
      scrollback: TERMINAL_SCROLLBACK,
      cursorBlink: true,
      // Option as Meta is what Claude Code's word-jump and newline shortcuts expect on a Mac.
      macOptionIsMeta: true,
      theme: { background: TERMINAL_BACKGROUND, foreground: TERMINAL_FOREGROUND },
    });
    const fit = new FitAddon();
    term.loadAddon(fit);
    term.open(host);
    fit.fit();

    api
      .termAttach(id, term.cols, term.rows, {
        onOutput: (bytes) => term.write(bytes),
        onExit: (code) => onexit?.(code),
      })
      .catch((e: unknown) => onerror?.(String(e)));

    const typing = term.onData((data) => void api.termWrite(id, data));
    const resizing = term.onResize(({ cols, rows }) => void api.termResize(id, cols, rows));
    // The pane changes size with the window and with the moves sidebar; the terminal follows.
    const observer = new ResizeObserver(() => fit.fit());
    observer.observe(host);
    term.focus();

    return () => {
      observer.disconnect();
      typing.dispose();
      resizing.dispose();
      void api.termDetach(id);
      term.dispose();
    };
  });
</script>

<!-- A terminal is always left to right, whatever the language of the window around it. -->
<div class="terminal" dir="ltr" bind:this={host}></div>

<style>
  .terminal {
    block-size: 100%;
    min-block-size: 0;
    padding: 10px 12px;
    background: var(--term);
    border-radius: 0 10px 10px 10px;
    overflow: hidden;
  }
  .terminal :global(.xterm-viewport) {
    background: transparent !important;
  }
</style>
