//! QR codes for the setup window, so that nobody has to type an address on the phone.
//! Byte mode, error correction L, versions 1 to 5 (up to 106 characters): enough for our links.

const EC_AND_DATA: [(usize, usize); 5] = [(7, 19), (10, 34), (15, 55), (20, 80), (26, 108)];

pub type Grid = Vec<Vec<bool>>;

/// Multiplication in GF(256) with the QR polynomial 0x11D.
fn gf_mul(a: u8, b: u8) -> u8 {
    let (mut a, mut b, mut out) = (u16::from(a), b, 0u16);
    while b != 0 {
        if b & 1 != 0 {
            out ^= a;
        }
        a <<= 1;
        if a & 0x100 != 0 {
            a ^= 0x11D;
        }
        b >>= 1;
    }
    out as u8
}

fn error_correction(data: &[u8], count: usize) -> Vec<u8> {
    // Generator polynomial (x - 2^0)(x - 2^1)...
    let mut gen = vec![0u8; count];
    gen[count - 1] = 1;
    let mut root = 1u8;
    for _ in 0..count {
        for i in 0..count {
            gen[i] = gf_mul(gen[i], root);
            if i + 1 < count {
                gen[i] ^= gen[i + 1];
            }
        }
        root = gf_mul(root, 2);
    }
    let mut rest = vec![0u8; count];
    for &byte in data {
        let factor = byte ^ rest.remove(0);
        rest.push(0);
        for (r, g) in rest.iter_mut().zip(&gen) {
            *r ^= gf_mul(*g, factor);
        }
    }
    rest
}

fn codewords(text: &[u8], ec: usize, capacity: usize) -> Vec<u8> {
    let mut bits: Vec<bool> = Vec::new();
    let mut push = |value: usize, len: u32| bits.extend((0..len).rev().map(|i| value >> i & 1 == 1));
    push(0b0100, 4); // byte mode
    push(text.len(), 8);
    for &b in text {
        push(b.into(), 8);
    }
    bits.resize((bits.len() + 4).min(capacity * 8), false);
    bits.resize(bits.len().div_ceil(8) * 8, false);
    let mut data: Vec<u8> = bits.chunks(8).map(|c| c.iter().fold(0, |v, &b| v << 1 | u8::from(b))).collect();
    for pad in [0xEC, 0x11].into_iter().cycle().take(capacity - data.len()) {
        data.push(pad);
    }
    let check = error_correction(&data, ec);
    data.extend(check);
    data
}

fn mask_bit(mask: usize, x: usize, y: usize) -> bool {
    0 == match mask {
        0 => (x + y) % 2,
        1 => y % 2,
        2 => x % 3,
        3 => (x + y) % 3,
        4 => (x / 3 + y / 2) % 2,
        5 => x * y % 2 + x * y % 3,
        6 => (x * y % 2 + x * y % 3) % 2,
        _ => ((x + y) % 2 + x * y % 3) % 2,
    }
}

/// Long runs, blocks and an uneven mix are hard to read for a camera, so they cost points.
fn penalty(grid: &Grid) -> usize {
    let n = grid.len();
    let mut points = 0;
    for flip in [false, true] {
        for a in 0..n {
            let line: Vec<bool> = (0..n).map(|b| if flip { grid[b][a] } else { grid[a][b] }).collect();
            let mut run = 1;
            for b in 1..=n {
                if b < n && line[b] == line[b - 1] {
                    run += 1;
                } else {
                    if run >= 5 {
                        points += run - 2;
                    }
                    run = 1;
                }
            }
            for w in line.windows(11) {
                let finder = [true, false, true, true, true, false, true];
                if (w[..7] == finder && w[7..].iter().all(|b| !b)) || (w[4..] == finder && w[..4].iter().all(|b| !b)) {
                    points += 40;
                }
            }
        }
    }
    for y in 1..n {
        for x in 1..n {
            if grid[y][x] == grid[y - 1][x] && grid[y][x] == grid[y][x - 1] && grid[y][x] == grid[y - 1][x - 1] {
                points += 3;
            }
        }
    }
    let dark = grid.iter().flatten().filter(|&&d| d).count();
    points + (dark * 100 / (n * n)).abs_diff(50) / 5 * 10
}

/// The finished code, true = dark. None if the text is too long.
pub fn encode(text: &str) -> Option<Grid> {
    let bytes = text.as_bytes();
    let version = (1..=5).find(|v| bytes.len() + 2 <= EC_AND_DATA[v - 1].1)?;
    let (ec, capacity) = EC_AND_DATA[version - 1];
    let n = 17 + 4 * version;
    let mut grid = vec![vec![false; n]; n];
    let mut fixed = vec![vec![false; n]; n];
    let mut set = |grid: &mut Grid, x: usize, y: usize, dark: bool| {
        grid[y][x] = dark;
        fixed[y][x] = true;
    };
    for i in 0..n {
        set(&mut grid, 6, i, i % 2 == 0);
        set(&mut grid, i, 6, i % 2 == 0);
    }
    for (cx, cy) in [(3i32, 3i32), (n as i32 - 4, 3), (3, n as i32 - 4)] {
        for dy in -4..=4i32 {
            for dx in -4..=4i32 {
                let (x, y) = (cx + dx, cy + dy);
                if (0..n as i32).contains(&x) && (0..n as i32).contains(&y) {
                    let ring = dx.abs().max(dy.abs());
                    set(&mut grid, x as usize, y as usize, ring != 2 && ring != 4);
                }
            }
        }
    }
    if version > 1 {
        for dy in 0..5usize {
            for dx in 0..5usize {
                let ring = dx.abs_diff(2).max(dy.abs_diff(2));
                set(&mut grid, n - 9 + dx, n - 9 + dy, ring != 1);
            }
        }
    }
    // Room for the format bits, filled in per mask.
    let format_cells = |i: usize| -> [(usize, usize); 2] {
        let first = match i {
            0..=5 => (8, i),
            6 => (8, 7),
            7 => (8, 8),
            8 => (7, 8),
            _ => (14 - i, 8),
        };
        let second = if i < 8 { (n - 1 - i, 8) } else { (8, n - 15 + i) };
        [first, second]
    };
    for i in 0..15 {
        for (x, y) in format_cells(i) {
            set(&mut grid, x, y, false);
        }
    }
    set(&mut grid, 8, n - 8, true);

    let words = codewords(bytes, ec, capacity);
    let mut bits = words.iter().flat_map(|w| (0..8).rev().map(move |i| w >> i & 1 == 1));
    let mut right = n as i32 - 1;
    let mut upward = true;
    while right > 0 {
        if right == 6 {
            right = 5; // the column of the timing pattern
        }
        for step in 0..n {
            let y = if upward { n - 1 - step } else { step };
            for x in [right as usize, right as usize - 1] {
                if !fixed[y][x] {
                    grid[y][x] = bits.next().unwrap_or(false);
                }
            }
        }
        upward = !upward;
        right -= 2;
    }

    (0..8)
        .map(|mask| {
            let mut out = grid.clone();
            for y in 0..n {
                for x in 0..n {
                    out[y][x] ^= !fixed[y][x] && mask_bit(mask, x, y);
                }
            }
            let data = 0b01 << 3 | mask; // error correction L
            let mut rest = data;
            for _ in 0..10 {
                rest = rest << 1 ^ (rest >> 9) * 0x537;
            }
            let format = (data << 10 | rest) ^ 0x5412;
            for i in 0..15 {
                for (x, y) in format_cells(i) {
                    out[y][x] = format >> i & 1 == 1;
                }
            }
            out
        })
        .min_by_key(penalty)
}

/// Two rows per line of text. Light cells are drawn, because the window is dark.
pub fn to_text(grid: &Grid) -> String {
    const BORDER: usize = 2;
    let n = grid.len();
    let light = |x: usize, y: usize| {
        let inside = (BORDER..n + BORDER).contains(&x) && (BORDER..n + BORDER).contains(&y);
        y < n + 2 * BORDER && !(inside && grid[y - BORDER][x - BORDER])
    };
    let mut out = String::new();
    for y in (0..n + 2 * BORDER).step_by(2) {
        for x in 0..n + 2 * BORDER {
            out.push(match (light(x, y), light(x, y + 1)) {
                (true, true) => '█',
                (true, false) => '▀',
                (false, true) => '▄',
                (false, false) => ' ',
            });
        }
        out.push('\n');
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn error_correction_matches_the_example_of_the_standard() {
        // ISO/IEC 18004, Annex I: "01234567", version 1-M.
        let data = [0x10, 0x20, 0x0C, 0x56, 0x61, 0x80, 0xEC, 0x11, 0xEC, 0x11, 0xEC, 0x11, 0xEC, 0x11, 0xEC, 0x11];
        assert_eq!(error_correction(&data, 10), [0xA5, 0x24, 0xD4, 0xC1, 0xED, 0x36, 0xC7, 0x87, 0x2C, 0x55]);
    }

    #[test]
    fn size_follows_the_length_and_long_text_is_refused() {
        assert_eq!(encode("https://a.b/").unwrap().len(), 21);
        assert_eq!(encode(&"x".repeat(78)).unwrap().len(), 33);
        assert_eq!(encode(&"x".repeat(106)).unwrap().len(), 37);
        assert!(encode(&"x".repeat(107)).is_none());
    }

    #[test]
    fn text_has_a_light_border() {
        let grid = encode("https://a.b/").unwrap();
        let text = to_text(&grid);
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(lines.len(), 13);
        assert!(lines.iter().all(|l| l.chars().count() == 25 && l.starts_with("█") || l.starts_with('▀')));
        assert!(lines[0].chars().all(|c| c == '█'));
    }
}
