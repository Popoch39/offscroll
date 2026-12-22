//! Procedural textures: the noise that dries brushes and the grain of the sheet.

pub const NOISE_SIZE: usize = 256;
pub const PAPER_SIZE: [usize; 2] = [2048, 1152];

/// Mulberry32.
struct Rng(u32);

impl Rng {
    fn next(&mut self) -> f32 {
        self.0 = self.0.wrapping_add(0x6D2B_79F5);
        let s = self.0;
        let mut t = (s ^ (s >> 15)).wrapping_mul(1 | s);
        t = t.wrapping_add((t ^ (t >> 7)).wrapping_mul(61 | t)) ^ t;
        ((t ^ (t >> 14)) as f64 / 4_294_967_296.0) as f32
    }
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// Smooth value noise on a square lattice of `size` random values, which repeats every `size` units.
struct Lattice {
    size: usize,
    values: Vec<f32>,
}

impl Lattice {
    fn new(size: usize, rng: &mut Rng) -> Lattice {
        Lattice { size, values: (0..size * size).map(|_| rng.next()).collect() }
    }

    fn at(&self, x: f32, y: f32) -> f32 {
        let (x0, y0) = (x.floor(), y.floor());
        let ease = |t: f32| t * t * (3.0 - 2.0 * t);
        let (fx, fy) = (ease(x - x0), ease(y - y0));
        let size = self.size as i32;
        let value = |i: i32, j: i32| {
            let column = (x0 as i32 + i).rem_euclid(size) as usize;
            let row = (y0 as i32 + j).rem_euclid(size) as usize;
            self.values[row * self.size + column]
        };
        lerp(lerp(value(0, 0), value(1, 0), fx), lerp(value(0, 1), value(1, 1), fx), fy)
    }
}

/// Tileable noise with a flat histogram, so a dryness threshold of 0.3 removes exactly 30% of the paint.
pub fn noise() -> Vec<u8> {
    const CELLS: usize = 32;
    let mut rng = Rng(11);
    let coarse = Lattice::new(CELLS, &mut rng);
    let fine = Lattice::new(CELLS * 2, &mut rng);
    let step = CELLS as f32 / NOISE_SIZE as f32;
    let texel = |i: usize| ((i % NOISE_SIZE) as f32 * step, (i / NOISE_SIZE) as f32 * step);
    let count = NOISE_SIZE * NOISE_SIZE;
    let values: Vec<f32> = (0..count)
        .map(|i| {
            let (x, y) = texel(i);
            coarse.at(x, y) * 0.7 + fine.at(x * 2.0, y * 2.0) * 0.3
        })
        .collect();
    let mut order: Vec<usize> = (0..count).collect();
    order.sort_by(|&a, &b| values[a].total_cmp(&values[b]));
    let mut out = vec![0; count];
    for (rank, &i) in order.iter().enumerate() {
        out[i] = (rank * 255 / count) as u8;
    }
    out
}

/// Fibres and tooth of the sheet, 0.5 on average. Tiles sideways: a screen wider than 16:9 shows more than one sheet.
pub fn paper() -> Vec<u8> {
    let noise = Lattice::new(256, &mut Rng(7));
    let fbm = |x: f32, y: f32| {
        noise.at(x, y) * 0.55
            + noise.at(x * 2.1 + 17.0, y * 2.1 + 5.0) * 0.29
            + noise.at(x * 4.3 + 3.0, y * 4.3 + 31.0) * 0.16
    };
    let [w, h] = PAPER_SIZE;
    // The pattern was drawn on a sheet 1024 units wide.
    const WIDTH: f32 = 1024.0;
    const JOIN: f32 = 192.0;
    let unit = WIDTH / w as f32;
    let relief = |x: f32, y: f32| {
        let clouds = (fbm(x * 0.009, y * 0.009) - 0.5) * 0.5;
        let tooth = (noise.at(x * 0.9, y * 0.8) - 0.5) * 0.28;
        let fibres = (noise.at(x * 0.11, y * 0.62 + 40.0) - 0.5) * 0.2;
        let fleck = noise.at(x * 0.05 + y * 0.9, y * 0.05 - x * 0.03) > 0.93;
        clouds + tooth + fibres - if fleck { 0.12 } else { 0.0 }
    };
    let row = |j: usize, out: &mut [u8]| {
        for (i, texel) in out.iter_mut().enumerate() {
            let (x, y) = (i as f32 * unit, j as f32 * unit);
            let mut n = relief(x, y);
            let join = (x - (WIDTH - JOIN)) / JOIN;
            if join > 0.0 {
                // Turns into what lies left of the sheet. Sine and cosine keep the grain as strong all along.
                let (next, this) = (join * std::f32::consts::FRAC_PI_2).sin_cos();
                n = n * this + relief(x - WIDTH, y) * next;
            }
            *texel = ((0.5 + n).clamp(0.0, 1.0) * 255.0) as u8;
        }
    };
    let mut out = vec![0; w * h];
    let threads = std::thread::available_parallelism().map_or(1, usize::from);
    let band = h.div_ceil(threads);
    std::thread::scope(|scope| {
        for (n, rows) in out.chunks_mut(band * w).enumerate() {
            let row = &row;
            scope.spawn(move || rows.chunks_mut(w).enumerate().for_each(|(i, texels)| row(n * band + i, texels)));
        }
    });
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn noise_is_spread_evenly() {
        let mut counts = [0u32; 256];
        for v in noise() {
            counts[usize::from(v)] += 1;
        }
        let even = (NOISE_SIZE * NOISE_SIZE / 255) as u32;
        assert!(counts[..255].iter().all(|c| c.abs_diff(even) <= 1));
    }

    #[test]
    fn paper_repeats_sideways_without_a_seam() {
        let texels = paper();
        let [w, _] = PAPER_SIZE;
        // Tone of a block of the sheet, on each side of a column. Blocks average the fine grain out.
        let step = |column: usize| -> f64 {
            let block = |start: usize, row: usize| -> f64 {
                let sum: u32 = (0..32)
                    .flat_map(|y| (0..16).map(move |x| (row + y) * w + (start + x) % w))
                    .map(|i| u32::from(texels[i]))
                    .sum();
                f64::from(sum) / 512.0
            };
            let rows = PAPER_SIZE[1] / 32;
            (0..rows).map(|r| (block(column + w - 16, r * 32) - block(column, r * 32)).abs()).sum::<f64>() / rows as f64
        };
        let usual = (1..16).map(|i| step(i * w / 16)).sum::<f64>() / 15.0;
        assert!(step(0) < usual * 1.5, "seam: the tone steps by {}, against {usual} elsewhere", step(0));
    }

    #[test]
    fn paper_is_neutral_on_average() {
        let texels = paper();
        let mean = texels.iter().map(|&v| f64::from(v)).sum::<f64>() / texels.len() as f64;
        assert!((mean - 127.5).abs() < 8.0, "mean {mean}");
    }
}
