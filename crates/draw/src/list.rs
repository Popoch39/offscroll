use crate::{Atlas, Mode, Part, PartId, Pigment, Transform, Vertex, pigment};

/// What the camera sees.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct View {
    /// Paint-space point at the centre of the screen.
    pub center: [f32; 2],
    /// 1 shows one paint unit per pixel at 2560x1440. Other resolutions show the same framing: at least 2560x1440 units
    /// at zoom 1, and more on the longer side when the window is not 16:9.
    pub zoom: f32,
    /// Pixels.
    pub size: [f32; 2],
    /// Seconds. Only drives slow ambient motion such as mist.
    pub time: f32,
}

impl View {
    /// Screen pixels per paint unit.
    pub fn scale(&self) -> f32 {
        self.zoom * (self.size[0] / 2560.0).min(self.size[1] / 1440.0)
    }

    /// Half the visible area, in paint units.
    pub fn half_extent(&self) -> [f32; 2] {
        let s = self.scale();
        [self.size[0] / (2.0 * s), self.size[1] / (2.0 * s)]
    }

    pub fn to_screen(&self, p: [f32; 2]) -> [f32; 2] {
        let s = self.scale();
        [
            (p[0] - self.center[0]) * s + self.size[0] * 0.5,
            (p[1] - self.center[1]) * s + self.size[1] * 0.5,
        ]
    }

    fn is_usable(&self) -> bool {
        let s = self.scale();
        s.is_finite() && s > 0.0
    }
}

/// One cross-section of a live brush stroke.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct StrokeRow {
    pub at: [f32; 2],
    pub half_width: f32,
    /// 0 is a loaded brush, 1 leaves almost nothing.
    pub dryness: f32,
    /// Distance along the stroke, which anchors its bristles.
    pub length: f32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Align {
    #[default]
    Left,
    Center,
    Right,
}

/// Everything one frame draws. Reuse the same list every frame: it keeps its capacity.
///
/// The public fields are the brush: they apply to whatever is drawn next.
/// Quads that end up entirely outside the view, or with a coordinate that is not finite, are dropped.
#[derive(Clone, Debug)]
pub struct DrawList {
    pub transform: Transform,
    pub alpha: f32,
    /// 1 turns ink into pigment, -1 turns everything into bare paper, 0 keeps the part as painted.
    pub to_pigment: f32,
    /// 0..1: fades limbs on the far side of a body toward the paper.
    pub far: f32,
    /// 0..1: eats the paint away.
    pub dissolve: f32,
    /// Index into `pigments`, 0..8.
    pub pigment: u8,
    /// Whole frame, 0..1: the KO flash, ink turned white on black. Back to 0 at every `begin`.
    pub negative: f32,
    /// Whole frame. Kept from one frame to the next.
    pub pigments: [Pigment; 8],
    view: View,
    /// Pixels per paint unit, 0 while the view is unusable.
    scale: f32,
    /// Visible area: x0, y0, x1, y1.
    visible: [f32; 4],
    vertices: Vec<Vertex>,
}

impl Default for DrawList {
    fn default() -> Self {
        DrawList {
            transform: Transform::IDENTITY,
            alpha: 1.0,
            to_pigment: 0.0,
            far: 0.0,
            dissolve: 0.0,
            pigment: 0,
            negative: 0.0,
            pigments: pigment::ALL.map(|(_, p)| p),
            view: View::default(),
            scale: 0.0,
            visible: EVERYWHERE,
            vertices: Vec::with_capacity(DrawList::FIRST_QUADS * 4),
        }
    }
}

const EVERYWHERE: [f32; 4] = [f32::MIN, f32::MIN, f32::MAX, f32::MAX];

/// Strips a bent ribbon is cut into, along its length.
const STRIPS: usize = 4;
/// Pixels a bend may skew the texture of a ribbon before the ribbon is cut into strips.
const SKEW: f32 = 1.5;
/// Pixels a ribbon's edge may stray from a smooth curve.
const FLAT: f32 = 0.2;

type Corner = ([f32; 2], [f32; 2]);

impl DrawList {
    /// Quads a new list holds before it has to grow. Above the heaviest frame of a match, which must never allocate.
    pub const FIRST_QUADS: usize = 24_000;

    pub fn new() -> DrawList {
        DrawList::default()
    }

    /// Starts a frame: empties the list and resets the brush.
    pub fn begin(&mut self, view: View) {
        self.vertices.clear();
        self.view = view;
        self.negative = 0.0;
        self.pigment = 0;
        self.transform = Transform::IDENTITY;
        self.reset();
        if view.is_usable() {
            let [w, h] = view.half_extent();
            let [x, y] = view.center;
            self.scale = view.scale();
            self.visible = [x - w, y - h, x + w, y + h];
        } else {
            self.scale = 0.0;
            self.visible = EVERYWHERE;
        }
    }

    /// Back to a full, opaque brush. Keeps the transform and the pigment.
    pub fn reset(&mut self) {
        self.alpha = 1.0;
        self.to_pigment = 0.0;
        self.far = 0.0;
        self.dissolve = 0.0;
    }

    pub fn view(&self) -> &View {
        &self.view
    }

    /// 4 per quad: top left, top right, bottom left, bottom right.
    pub fn vertices(&self) -> &[Vertex] {
        &self.vertices
    }

    pub fn quads(&self) -> usize {
        self.vertices.len() / 4
    }

    /// Draws a whole part. `angle` in degrees, clockwise on screen.
    pub fn sprite(&mut self, atlas: &Atlas, part: PartId, at: [f32; 2], angle: f32, scale: [f32; 2]) {
        self.place(atlas.get(part), at, angle, scale);
    }

    fn place(&mut self, p: &Part, at: [f32; 2], angle: f32, scale: [f32; 2]) {
        if p.is_empty() {
            return;
        }
        let m = self.transform.then_inner(&Transform::new(at, angle, scale));
        // One extra pixel of empty padding all around, so a part painted up to its edge still has a smooth edge.
        let [sx, sy] = m.axis_scales();
        let (ex, ey) = (self.pixels(p, sx), self.pixels(p, sy));
        let [x0, y0, x1, y1] = [p.bounds[0] - ex, p.bounds[1] - ey, p.bounds[2] + ex, p.bounds[3] + ey];
        let corner = |x, y| (m.apply([x, y]), p.uv(x, y));
        let q = [corner(x0, y0), corner(x1, y0), corner(x0, y1), corner(x1, y1)];
        self.atlas_quad(p.page, q);
    }

    /// One screen pixel in part units, for a part drawn at `scale`, within its padding.
    fn pixels(&self, p: &Part, scale: f32) -> f32 {
        let px = self.scale * scale;
        if px > 0.0 { (1.0 / px).min(p.margin) } else { 0.0 }
    }

    /// Bends a straight part along a polyline. The stretch `u` of the part (its X axis) is laid on the whole line, and
    /// what the part has beyond `u` sticks out at both ends. `width` scales the part across the line, from 0 at the
    /// start to 1 at the end.
    pub fn ribbon(
        &mut self,
        atlas: &Atlas,
        part: PartId,
        points: &[[f32; 2]],
        u: [f32; 2],
        width: impl Fn(f32) -> f32,
    ) {
        self.bend(atlas.get(part), points, u, width, true);
    }

    /// A ribbon that shows the stretch `u` of the part and nothing beyond it. For ropes, which are cut to length.
    pub fn ribbon_cut(
        &mut self,
        atlas: &Atlas,
        part: PartId,
        points: &[[f32; 2]],
        u: [f32; 2],
        width: impl Fn(f32) -> f32,
    ) {
        self.bend(atlas.get(part), points, u, width, false);
    }

    fn bend(
        &mut self,
        p: &Part,
        points: &[[f32; 2]],
        u: [f32; 2],
        width: impl Fn(f32) -> f32,
        overhang: bool,
    ) {
        let total: f32 = points.windows(2).map(|w| distance(w[0], w[1])).sum();
        if p.is_empty() || total.is_nan() || total < 0.01 {
            return;
        }
        let k = (u[1] - u[0]) / total;
        let [x0, y0, x1, y1] = p.bounds;
        let [sx, sy] = self.transform.axis_scales();
        let line_scale = sx.max(sy);
        let n = points.len();
        let tangent_at = |i: usize| tangent(points[i.saturating_sub(1)], points[(i + 1).min(n - 1)]);
        // Half the width, and the unit of the line, in pixels. Without a view, one unit counts as one pixel.
        let unit = line_scale * if self.scale > 0.0 { self.scale } else { 1.0 };
        let reach = y0.abs().max(y1.abs()) * unit;
        let sharpest = (1..n).map(|i| turn(tangent_at(i - 1), tangent_at(i)).abs()).fold(0.0, f32::max);
        // A quad is two triangles, so a bend skews the texture across it. Narrow strips hide that.
        let strips = if reach * width(0.5).abs().max(1.0) * sharpest > SKEW { STRIPS } else { 1 };

        let mut before: Option<[Corner; STRIPS + 1]> = None;
        let mut row = |list: &mut Self, at: [f32; 2], t: [f32; 2], u: f32, w: f32| {
            let e = list.pixels(p, line_scale * w.abs());
            let mut now = [([0.0; 2], [0.0; 2]); STRIPS + 1];
            for (i, corner) in now.iter_mut().enumerate().take(strips + 1) {
                let v = y0 - e + (y1 - y0 + 2.0 * e) * i as f32 / strips as f32;
                *corner = ([at[0] - t[1] * w * v, at[1] + t[0] * w * v], p.uv(u, v));
            }
            if let Some(last) = &before {
                // Inside a tight bend an edge would run backwards and fold the ribbon over: it waits where it is
                // instead, which leaves an empty triangle.
                for i in 0..=strips {
                    let folds = |a: Corner, b: Corner, c: Corner| area(a.0, b.0, c.0) * w < 0.0;
                    if (i < strips && folds(last[i], now[i], last[i + 1]))
                        || (i > 0 && folds(last[i], now[i - 1], now[i]))
                    {
                        now[i].0 = last[i].0;
                    }
                }
                let m = list.transform;
                for i in 0..strips {
                    let q = [last[i], now[i], last[i + 1], now[i + 1]].map(|(at, uv)| (m.apply(at), uv));
                    list.atlas_quad(p.page, q);
                }
            }
            before = Some(now);
        };
        let mut done = 0.0;
        for (i, &at) in points.iter().enumerate() {
            let t = tangent_at(i);
            if overhang && i == 0 && x0 < u[0] {
                let e = (u[0] - x0) / k.max(0.4);
                row(self, [at[0] - t[0] * e, at[1] - t[1] * e], t, x0, width(0.0));
            }
            if i > 0 {
                let (from, t0) = (points[i - 1], tangent_at(i - 1));
                let length = distance(from, at);
                // Enough steps for the outer edge to pass for a curve.
                let angle = turn(t0, t).abs();
                let sag = (length * unit + reach * width(done / total).abs() * angle) * angle / 8.0;
                let steps = (sag / FLAT).sqrt().ceil().clamp(1.0, 8.0) as usize;
                for j in 1..steps {
                    let s = j as f32 / steps as f32;
                    let (mid, along) = curve(from, t0, at, t, length, s);
                    let d = done + length * s;
                    row(self, mid, along, u[0] + d * k, width(d / total));
                }
                done += length;
            }
            row(self, at, t, u[0] + done * k, width(done / total));
            if overhang && i == n - 1 && x1 > u[1] {
                let e = x1 - u[1];
                row(self, [at[0] + t[0] * e, at[1] + t[1] * e], t, x1, width(1.0));
            }
        }
    }

    /// Warps the box `area` (x0, y0, x1, y1, in part units) of a part over a grid of `grid` cells.
    /// `f(u, v)` gives the position of each grid point, for u and v in 0..1.
    pub fn patch(
        &mut self,
        atlas: &Atlas,
        part: PartId,
        grid: [usize; 2],
        area: [f32; 4],
        f: impl Fn(f32, f32) -> [f32; 2],
    ) {
        let p = atlas.get(part);
        let m = self.transform;
        let [x0, y0, x1, y1] = area;
        let corner = |i: usize, j: usize| {
            let (u, v) = (i as f32 / grid[0] as f32, j as f32 / grid[1] as f32);
            (m.apply(f(u, v)), p.uv(x0 + (x1 - x0) * u, y0 + (y1 - y0) * v))
        };
        for j in 0..grid[1] {
            let (mut top, mut bottom) = (corner(0, j), corner(0, j + 1));
            for i in 1..=grid[0] {
                let (top_next, bottom_next) = (corner(i, j), corner(i, j + 1));
                self.atlas_quad(p.page, [top, top_next, bottom, bottom_next]);
                (top, bottom) = (top_next, bottom_next);
            }
        }
    }

    /// Paints a live brush stroke. `tone` 1 is normal ink; lower is more diluted.
    pub fn stroke(&mut self, rows: &[StrokeRow], seed: f32, tone: f32) {
        let m = self.transform;
        let [sx, sy] = m.axis_scales();
        let px = self.scale * sx.max(sy);
        // Room for a smooth edge. Under half a pixel wide, a stroke gets lighter instead of thinner, or it would fall
        // between pixels.
        let soft = if px > 0.0 { 1.0 / px } else { 0.0 };
        let mut before: Option<(Corner, Corner, [f32; 4])> = None;
        for (i, r) in rows.iter().enumerate() {
            let t = tangent(rows[i.saturating_sub(1)].at, rows[(i + 1).min(rows.len() - 1)].at);
            let w = r.half_width.max(0.0);
            let outer = w + soft;
            let thinnest = (0.25 * soft).max(1e-3);
            let v = outer / w.max(thinnest);
            let alpha = self.alpha * (w / thinnest).min(1.0);
            let left = m.apply([r.at[0] + t[1] * outer, r.at[1] - t[0] * outer]);
            let right = m.apply([r.at[0] - t[1] * outer, r.at[1] + t[0] * outer]);
            let params = [alpha, self.to_pigment, r.dryness, tone];
            let now = ((left, [r.length, -v]), (right, [r.length, v]), params);
            if let Some(last) = before.replace(now) {
                self.quad(Mode::Stroke, 0, seed, [last.0, now.0, last.1, now.1], [last.2, now.2, last.2, now.2]);
            }
        }
    }

    /// Paints a procedural shape in a box: a [`Mode::Drop`] or a [`Mode::Bloom`]. `half` is half its size.
    /// See [`Mode`] for the meaning of `extra`.
    pub fn shape(&mut self, mode: Mode, at: [f32; 2], half: [f32; 2], angle: f32, extra: [f32; 3]) {
        let m = self.transform.then_inner(&Transform::new(at, angle, half));
        let [sx, sy] = m.axis_scales();
        let edge = |axis: f32| {
            let px = self.scale * axis;
            // A bloom's ragged front can pass its nominal radius.
            let slack = if mode == Mode::Bloom { 0.12 } else { 0.0 };
            1.0 + slack + if px > 0.0 { (1.0 / px).min(4.0) } else { 0.0 }
        };
        let (x, y) = (edge(sx), edge(sy));
        let q = [[-x, -y], [x, -y], [-x, y], [x, y]].map(|p| (m.apply(p), p));
        let params = [self.alpha, self.to_pigment, extra[0], extra[1]];
        self.quad(mode, 0, extra[2], q, [params; 4]);
    }

    /// Covers the full width of the screen, between two heights (-1 is the top of the screen, 1 the bottom), with
    /// [`Mode::Paper`] or [`Mode::Mist`]. `repeat` stretches the pattern sideways. Ignores the transform.
    pub fn screen(&mut self, mode: Mode, height: [f32; 2], repeat: f32, seed: f32) {
        if self.scale == 0.0 {
            return;
        }
        let [x0, _, x1, _] = self.visible;
        let half = self.view.half_extent()[1];
        let [y0, y1] = height.map(|h| self.view.center[1] + h * half);
        let u = self.view.center[0] * 0.0004 * repeat;
        let q = [
            ([x0, y0], [u, 0.0]),
            ([x1, y0], [u + repeat, 0.0]),
            ([x0, y1], [u, 1.0]),
            ([x1, y1], [u + repeat, 1.0]),
        ];
        self.quad(mode, 0, seed, q, [[self.alpha, self.to_pigment, 0.0, 0.0]; 4]);
    }

    /// Covers the screen with a plain colour at the brush's alpha, for fades. Ignores the transform.
    pub fn fill(&mut self, color: [f32; 3]) {
        if self.scale == 0.0 {
            return;
        }
        let [x0, y0, x1, y1] = self.visible;
        let q = [[x0, y0], [x1, y0], [x0, y1], [x1, y1]].map(|p| (p, [0.0, 0.0]));
        self.quad(Mode::Solid, 0, 0.0, q, [[self.alpha, color[0], color[1], color[2]]; 4]);
    }

    /// Debug: outlined circle.
    pub fn circle(&mut self, at: [f32; 2], radius: f32, color: [f32; 4]) {
        self.capsule(at, at, radius, color);
    }

    /// Debug: outlined capsule around the segment `a`-`b`.
    pub fn capsule(&mut self, a: [f32; 2], b: [f32; 2], radius: f32, color: [f32; 4]) {
        self.pill(Mode::Outline, a, b, radius, color);
    }

    /// A solid line with round ends, never thinner than a pixel.
    pub fn line(&mut self, a: [f32; 2], b: [f32; 2], width: f32, color: [f32; 4]) {
        let [sx, sy] = self.transform.axis_scales();
        let px = self.scale * sx.max(sy);
        let thinnest = if px > 0.0 { 0.5 / px } else { 0.0 };
        self.pill(Mode::Solid, a, b, (width * 0.5).max(thinnest), color);
    }

    fn pill(&mut self, mode: Mode, a: [f32; 2], b: [f32; 2], radius: f32, color: [f32; 4]) {
        if radius.is_nan() || radius <= 0.0 {
            return;
        }
        let m = self.transform;
        let t = tangent(a, b);
        let long = distance(a, b) * 0.5 / radius;
        let mid = [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5];
        let [sx, sy] = m.axis_scales();
        let px = self.scale * radius * sx.min(sy);
        let edge = 1.0 + if px > 0.0 { (1.5 / px).min(4.0) } else { 0.0 };
        let (x, y) = (long + edge, edge);
        let q = [[-x, -y], [x, -y], [-x, y], [x, y]].map(|p| {
            let (dx, dy) = (p[0] * radius, p[1] * radius);
            (m.apply([mid[0] + t[0] * dx - t[1] * dy, mid[1] + t[1] * dx + t[0] * dy]), p)
        });
        let params = [color[3] * self.alpha, color[0], color[1], color[2]];
        self.quad(mode, 0, long, q, [params; 4]);
    }

    /// Writes one line with the brush, its baseline at `at`. `size` is the em height in paint units.
    /// Returns the width of the line. Characters without a glyph leave a gap.
    pub fn text(&mut self, atlas: &Atlas, text: &str, at: [f32; 2], size: f32, align: Align) -> f32 {
        let width = DrawList::text_width(atlas, text, size);
        let scale = size / atlas.em();
        let mut x = at[0]
            - match align {
                Align::Left => 0.0,
                Align::Center => width * 0.5,
                Align::Right => width,
            };
        for c in text.chars() {
            if let Some(id) = atlas.glyph(c) {
                self.place(atlas.get(id), [x, at[1]], 0.0, [scale, scale]);
            }
            x += advance(atlas, c) * scale;
        }
        width
    }

    pub fn text_width(atlas: &Atlas, text: &str, size: f32) -> f32 {
        text.chars().map(|c| advance(atlas, c)).sum::<f32>() * size / atlas.em()
    }

    fn atlas_quad(&mut self, page: u8, corners: [Corner; 4]) {
        let params = [self.alpha, self.to_pigment, self.far, self.dissolve];
        self.quad(Mode::Atlas, page, 0.0, corners, [params; 4]);
    }

    fn quad(&mut self, mode: Mode, page: u8, seed: f32, corners: [Corner; 4], params: [[f32; 4]; 4]) {
        let (mut lo, mut hi) = ([f32::MAX; 2], [f32::MIN; 2]);
        let mut finite = true;
        for (at, _) in &corners {
            finite &= at[0].is_finite() && at[1].is_finite();
            lo = [lo[0].min(at[0]), lo[1].min(at[1])];
            hi = [hi[0].max(at[0]), hi[1].max(at[1])];
        }
        let v = &self.visible;
        if !finite || self.alpha <= 0.0 || hi[0] < v[0] || lo[0] > v[2] || hi[1] < v[1] || lo[1] > v[3] {
            return;
        }
        let tag = [mode as u8, self.pigment.min(7), page, 0];
        self.vertices.extend([0, 1, 2, 3].map(|i| Vertex {
            pos: corners[i].0,
            uv: corners[i].1,
            params: params[i],
            seed,
            tag,
        }));
    }
}

/// Pen movement in part units. An unknown character is as wide as half an em.
fn advance(atlas: &Atlas, c: char) -> f32 {
    match atlas.glyph(c) {
        Some(id) => atlas.get(id).advance,
        None => atlas.em() * 0.5,
    }
}

fn distance(a: [f32; 2], b: [f32; 2]) -> f32 {
    let (x, y) = (b[0] - a[0], b[1] - a[1]);
    (x * x + y * y).sqrt()
}

/// Unit vector from `a` to `b`, along X when they coincide.
fn tangent(a: [f32; 2], b: [f32; 2]) -> [f32; 2] {
    let d = distance(a, b);
    if d > 1e-6 { [(b[0] - a[0]) / d, (b[1] - a[1]) / d] } else { [1.0, 0.0] }
}

/// Twice the area of a triangle, positive when it turns clockwise on screen.
fn area(a: [f32; 2], b: [f32; 2], c: [f32; 2]) -> f32 {
    (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
}

/// Signed angle from one unit vector to another, in radians.
fn turn(a: [f32; 2], b: [f32; 2]) -> f32 {
    (a[0] * b[1] - a[1] * b[0]).atan2(a[0] * b[0] + a[1] * b[1])
}

/// Point and unit tangent at `s` (0..1) of the smooth curve from `a` to `b` with the given unit tangents.
fn curve(a: [f32; 2], ta: [f32; 2], b: [f32; 2], tb: [f32; 2], length: f32, s: f32) -> ([f32; 2], [f32; 2]) {
    let (s2, s3) = (s * s, s * s * s);
    let point = [0, 1].map(|i| {
        (2.0 * s3 - 3.0 * s2 + 1.0) * a[i]
            + (3.0 * s2 - 2.0 * s3) * b[i]
            + ((s3 - 2.0 * s2 + s) * ta[i] + (s3 - s2) * tb[i]) * length
    });
    let slope = [0, 1].map(|i| {
        6.0 * (s2 - s) * (a[i] - b[i])
            + ((3.0 * s2 - 4.0 * s + 1.0) * ta[i] + (3.0 * s2 - 2.0 * s) * tb[i]) * length
    });
    (point, tangent([0.0; 2], slope))
}
