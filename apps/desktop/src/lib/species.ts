import type { Cell, Domain } from "./types";

// Same algorithm as crates/core/src/sigil.rs, kept here only so Settings can draw the seven
// species without a round trip. The app's creatures always come from the Rust side.
function fnv1a(s: string): number {
  let h = 2166136261;
  for (let i = 0; i < s.length; i++) {
    h ^= s.charCodeAt(i);
    h = Math.imul(h, 16777619) >>> 0;
  }
  return h;
}
function next(h: number): number {
  h ^= h << 13;
  h >>>= 0;
  h ^= h >>> 17;
  h ^= h << 5;
  return h >>> 0;
}

export function sigilPreview(dom: Domain, seed = "species"): Cell[] {
  let h = fnv1a(seed) || 1;
  const grid: string[] = [];
  const r = () => ((h = next(h)), h % 100);
  const set = (x: number, y: number) => {
    for (const px of [x, 7 - x]) {
      const k = `${px},${y}`;
      if (!grid.includes(k)) grid.push(k);
    }
  };
  const fill = (y0: number, y1: number, p: (x: number, y: number) => number) => {
    for (let y = y0; y <= y1; y++) for (let x = 0; x < 4; x++) if (r() < p(x, y)) set(x, y);
  };
  let ex: number, ey: number;
  switch (dom) {
    case "music":
      fill(1, 6, (x, y) =>
        x >= 1 ? Math.trunc(92 - Math.abs(y - 3.5) * 14) : y > 1 && y < 6 ? 60 : 8,
      );
      set(3, 0);
      set(3, 7);
      if (r() < 50) set(2, 0);
      ex = 1 + (r() % 2);
      ey = 2 + (r() % 2);
      break;
    case "electronics":
      fill(1, 6, (x) => (x >= 2 ? 88 : 0));
      for (let y = 2; y < 8; y++) {
        if (r() < 70) set(0, y);
        if (r() < 55) set(1, y);
      }
      if (r() < 60) set(2, 0);
      ex = 2;
      ey = 1 + (r() % 2);
      break;
    case "web":
      fill(0, 3, (x, y) => (y === 0 ? (x >= 2 ? 70 : 0) : x >= 1 ? 92 : 50));
      for (let y = 4; y < 8; y++) {
        if (r() < 75) set(1, y);
        if (r() < 55) set(3, y);
        if (r() < 35) set(0, y);
      }
      ex = 1 + (r() % 2);
      ey = 1 + (r() % 2);
      break;
    case "hardware":
      fill(1, 5, (x, y) => (x >= 1 ? 94 : y === 1 || y === 5 ? 20 : 60));
      set(3, 0);
      if (r() < 50) set(2, 0);
      set(1, 6);
      set(1, 7);
      if (r() < 50) set(2, 6);
      ex = 1 + (r() % 2);
      ey = 2;
      break;
    case "design":
      fill(1, 5, (x, y) => (y === 1 ? (x >= 2 ? 90 : 0) : x >= 1 ? 95 : 70));
      set(1, 6);
      set(3, 6);
      if (r() < 50) set(0, 6);
      set(1, 7);
      if (r() < 60) set(3, 7);
      ex = 1 + (r() % 2);
      ey = 2 + (r() % 2);
      break;
    case "learning":
      set(0, 0);
      set(1, 1);
      if (r() < 50) set(0, 1);
      fill(2, 6, (x, y) => (y === 2 ? (x >= 1 ? 92 : 30) : x >= 1 ? 96 : 60));
      set(1, 7);
      if (r() < 50) set(2, 7);
      ex = 1;
      ey = 3;
      break;
    default:
      fill(0, 1, (x) => (x <= 1 ? 30 : 20));
      fill(2, 5, (x) => (x >= 2 ? 82 : 42));
      for (let y = 2; y < 6; y++) set(3, y);
      fill(6, 7, (x) => (x < 2 ? 52 : 30));
      ex = 1 + (r() % 2);
      ey = 2 + (r() % 2);
  }
  set(ex, ey);
  set(ex + 1, ey);
  const eyes = new Set([`${ex},${ey}`, `${7 - ex},${ey}`]);
  return grid
    .map((k) => {
      const [x, y] = k.split(",").map(Number) as [number, number];
      const eye = eyes.has(k);
      return {
        k: (eye ? 100 : 0) + Math.abs(x - 3.5) + Math.abs(y - 3.5) + r() / 60,
        c: { x, y, eye },
      };
    })
    .sort((a, b) => a.k - b.k)
    .map((o) => o.c);
}
