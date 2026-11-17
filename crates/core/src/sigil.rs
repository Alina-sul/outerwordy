//! The creature. An 8×8 mirrored sprite grown from the project id, with a species decided by
//! the domain. Cells come back in reveal order: body from the centre outward, eyes last.
//!
//! This is a line-for-line port of the generator in the design page, so the picture a project
//! shows in the app is the one the proposal promised.

use serde::Serialize;

use crate::model::Domain;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Cell {
    pub x: u8,
    pub y: u8,
    pub eye: bool,
}

fn fnv1a(s: &str) -> u32 {
    let mut h: u32 = 2166136261;
    for b in s.encode_utf16() {
        h ^= b as u32;
        h = h.wrapping_mul(16777619);
    }
    h
}

fn xorshift(mut h: u32) -> u32 {
    h ^= h << 13;
    h ^= h >> 17;
    h ^= h << 5;
    h
}

struct Grid {
    h: u32,
    cells: Vec<(u8, u8)>,
}

impl Grid {
    fn r(&mut self) -> u32 {
        self.h = xorshift(self.h);
        self.h % 100
    }
    fn set(&mut self, x: u8, y: u8) {
        for px in [x, 7 - x] {
            if !self.cells.contains(&(px, y)) {
                self.cells.push((px, y));
            }
        }
    }
    fn fill(&mut self, y0: u8, y1: u8, p: impl Fn(u8, u8) -> u32) {
        for y in y0..=y1 {
            for x in 0..4u8 {
                if self.r() < p(x, y) {
                    self.set(x, y);
                }
            }
        }
    }
}

/// Grows the creature for `seed` as a `domain` species.
pub fn sigil(seed: &str, domain: Domain) -> Vec<Cell> {
    let h = fnv1a(seed);
    let mut g = Grid { h: if h == 0 { 1 } else { h }, cells: Vec::new() };
    let (ex, ey): (u8, u8);
    match domain {
        Domain::Music => {
            g.fill(1, 6, |x, y| {
                let mid = (y as f32 - 3.5).abs();
                if x >= 1 { (92.0 - mid * 14.0) as u32 } else if y > 1 && y < 6 { 60 } else { 8 }
            });
            g.set(3, 0);
            g.set(3, 7);
            if g.r() < 50 { g.set(2, 0); }
            ex = 1 + (g.r() % 2) as u8;
            ey = 2 + (g.r() % 2) as u8;
        }
        Domain::Electronics => {
            g.fill(1, 6, |x, _| if x >= 2 { 88 } else { 0 });
            for y in 2..8u8 {
                if g.r() < 70 { g.set(0, y); }
                if g.r() < 55 { g.set(1, y); }
            }
            if g.r() < 60 { g.set(2, 0); }
            ex = 2;
            ey = 1 + (g.r() % 2) as u8;
        }
        Domain::Web => {
            g.fill(0, 3, |x, y| if y == 0 { if x >= 2 { 70 } else { 0 } } else if x >= 1 { 92 } else { 50 });
            for y in 4..8u8 {
                if g.r() < 75 { g.set(1, y); }
                if g.r() < 55 { g.set(3, y); }
                if g.r() < 35 { g.set(0, y); }
            }
            ex = 1 + (g.r() % 2) as u8;
            ey = 1 + (g.r() % 2) as u8;
        }
        Domain::Hardware => {
            g.fill(1, 5, |x, y| if x >= 1 { 94 } else if y == 1 || y == 5 { 20 } else { 60 });
            g.set(3, 0);
            if g.r() < 50 { g.set(2, 0); }
            g.set(1, 6);
            g.set(1, 7);
            if g.r() < 50 { g.set(2, 6); }
            ex = 1 + (g.r() % 2) as u8;
            ey = 2;
        }
        Domain::Design => {
            g.fill(1, 5, |x, y| if y == 1 { if x >= 2 { 90 } else { 0 } } else if x >= 1 { 95 } else { 70 });
            g.set(1, 6);
            g.set(3, 6);
            if g.r() < 50 { g.set(0, 6); }
            g.set(1, 7);
            if g.r() < 60 { g.set(3, 7); }
            ex = 1 + (g.r() % 2) as u8;
            ey = 2 + (g.r() % 2) as u8;
        }
        Domain::Learning => {
            g.set(0, 0);
            g.set(1, 1);
            if g.r() < 50 { g.set(0, 1); }
            g.fill(2, 6, |x, y| if y == 2 { if x >= 1 { 92 } else { 30 } } else if x >= 1 { 96 } else { 60 });
            g.set(1, 7);
            if g.r() < 50 { g.set(2, 7); }
            ex = 1;
            ey = 3;
        }
        Domain::Software => {
            g.fill(0, 1, |x, _| if x <= 1 { 30 } else { 20 });
            g.fill(2, 5, |x, _| if x >= 2 { 82 } else { 42 });
            for y in 2..6u8 { g.set(3, y); }
            g.fill(6, 7, |x, _| if x < 2 { 52 } else { 30 });
            ex = 1 + (g.r() % 2) as u8;
            ey = 2 + (g.r() % 2) as u8;
        }
    }
    g.set(ex, ey);
    g.set(ex + 1, ey);
    let eyes = [(ex, ey), (7 - ex, ey)];
    let cells = g.cells.clone();
    let mut keyed: Vec<(f32, Cell)> = cells
        .into_iter()
        .map(|(x, y)| {
            let eye = eyes.contains(&(x, y));
            let d = (x as f32 - 3.5).abs() + (y as f32 - 3.5).abs();
            let k = if eye { 100.0 } else { 0.0 } + d + g.r() as f32 / 60.0;
            (k, Cell { x, y, eye })
        })
        .collect();
    keyed.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
    keyed.into_iter().map(|(_, c)| c).collect()
}

/// ASCII rendering for the CLI and tests: `#` body, `o` eye, `.` empty.
pub fn ascii(cells: &[Cell], progress: f32) -> String {
    let shown = (cells.len() as f32 * progress).round() as usize;
    let mut g = [[b'.'; 8]; 8];
    for (i, c) in cells.iter().enumerate() {
        g[c.y as usize][c.x as usize] = if i >= shown { b':' } else if c.eye { b'o' } else { b'#' };
    }
    g.iter().map(|r| String::from_utf8_lossy(r).into_owned()).collect::<Vec<_>>().join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stable_and_mirrored() {
        let a = sigil("partgeist", Domain::Software);
        let b = sigil("partgeist", Domain::Software);
        assert_eq!(a, b);
        for c in &a {
            assert!(a.iter().any(|d| d.x == 7 - c.x && d.y == c.y), "mirror of {c:?}");
        }
        assert_eq!(a.iter().filter(|c| c.eye).count(), 2);
        assert!(a[a.len() - 1].eye && a[a.len() - 2].eye, "eyes reveal last");
    }

    #[test]
    fn species_differ() {
        let shapes: Vec<_> = Domain::ALL.iter().map(|d| ascii(&sigil("same-seed", *d), 1.0)).collect();
        for i in 0..shapes.len() {
            for j in i + 1..shapes.len() {
                assert_ne!(shapes[i], shapes[j]);
            }
        }
    }

    #[test]
    fn matches_the_design_page_for_partgeist() {
        // Rendered by the page's JavaScript during the design pass.
        let expected = ".#....#.\n#..##..#\n.o####o.\n.######.\n...##...\n..####..\n#......#\n##....##";
        assert_eq!(ascii(&sigil("partgeist", Domain::Software), 1.0), expected);
    }
}
