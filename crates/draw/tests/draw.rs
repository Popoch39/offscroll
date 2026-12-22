use draw::{Align, Atlas, DrawList, Mode, StrokeRow, Transform, Vertex, View, pigment};

const ATLAS: &str = r#"(
    size: (1024, 512),
    padding: 16,
    em: 100.0,
    pages: ["atlas-0.png", "atlas-1.png"],
    parts: {
        "body.head": (page: 1, at: (16, 32), scale: 2.0, bounds: (-10.0, -20.0, 30.0, 40.0)),
        "body.tail": (at: (200, 16), bounds: (-10.0, -5.0, 210.0, 5.0)),
        "t.A": (at: (500, 100), scale: 2.0, bounds: (0.0, -70.0, 60.0, 0.0), advance: 64.0),
        "t.é": (at: (700, 100), scale: 2.0, bounds: (0.0, -90.0, 50.0, 0.0), advance: 56.0),
        "t. ": (advance: 30.0),
    },
)"#;

const VIEW: View = View { center: [0.0, 0.0], zoom: 1.0, size: [2560.0, 1440.0], time: 0.0 };

fn setup() -> (Atlas, DrawList) {
    let mut list = DrawList::new();
    list.begin(VIEW);
    (Atlas::parse(ATLAS).expect("valid atlas"), list)
}

fn near(a: [f32; 2], b: [f32; 2]) -> bool {
    (a[0] - b[0]).abs() < 1e-3 && (a[1] - b[1]).abs() < 1e-3
}

/// Position painted at a given point of a part, from the affine map its quad describes.
fn painted(quad: &[Vertex], atlas: &Atlas, name: &str, x: f32, y: f32) -> [f32; 2] {
    let part = atlas.get(atlas.part(name).expect("part"));
    let uv = part.uv(x, y);
    let (o, i, j) = (quad[0], quad[1], quad[2]);
    let u = (uv[0] - o.uv[0]) / (i.uv[0] - o.uv[0]);
    let v = (uv[1] - o.uv[1]) / (j.uv[1] - o.uv[1]);
    [0, 1].map(|k| o.pos[k] + (i.pos[k] - o.pos[k]) * u + (j.pos[k] - o.pos[k]) * v)
}

#[test]
fn a_heavy_frame_does_not_grow_the_list() {
    let (_, mut list) = setup();
    let start = list.vertices().as_ptr();
    for _ in 0..DrawList::FIRST_QUADS {
        list.circle([0.0, 0.0], 10.0, [0.0, 0.0, 0.0, 1.0]);
    }
    assert_eq!(list.quads(), DrawList::FIRST_QUADS);
    assert_eq!(list.vertices().as_ptr(), start, "the list moved to a larger block");
}

#[test]
fn atlas_maps_part_units_to_texels() {
    let (atlas, _) = setup();
    let head = atlas.get(atlas.part("body.head").expect("part"));
    assert_eq!(head.page, 1);
    assert!(near(head.uv(-10.0, -20.0), [16.0 / 1024.0, 32.0 / 512.0]));
    assert!(near(head.uv(30.0, 40.0), [96.0 / 1024.0, 152.0 / 512.0]));
    assert!(atlas.part("body.nothing").is_none());
}

#[test]
fn atlas_errors_name_the_part() {
    let error = |from: &str, to: &str| Atlas::parse(&ATLAS.replacen(from, to, 1)).expect_err("must be refused");
    assert!(error("at: (16, 32)", "at: (8, 32)").contains("parts.body.head: at"));
    assert!(error("page: 1", "page: 2").contains("parts.body.head: page"));
    assert!(error("(-10.0, -20.0,", "(90.0, -20.0,").contains("parts.body.head: bounds"));
    assert!(error("em: 100.0", "em: 0.0").contains("em"));
    assert!(!error("padding", "paddding").is_empty());
}

#[test]
fn sprite_places_the_part_origin_and_keeps_scale() {
    let (atlas, mut list) = setup();
    let head = atlas.part("body.head").expect("part");
    list.transform = Transform::new([100.0, 50.0], 0.0, [-1.0, 1.0]);
    list.sprite(&atlas, head, [10.0, 0.0], 90.0, [2.0, 3.0]);
    let quad = list.vertices();
    assert_eq!(quad.len(), 4);
    assert_eq!(quad[0].tag, [Mode::Atlas as u8, 0, 1, 0]);
    assert!(near(painted(quad, &atlas, "body.head", 0.0, 0.0), [90.0, 50.0]));
    // Clockwise on screen: the part's X axis points down, then the mirror flips left and right.
    assert!(near(painted(quad, &atlas, "body.head", 10.0, 0.0), [90.0, 70.0]));
    assert!(near(painted(quad, &atlas, "body.head", 0.0, 10.0), [120.0, 50.0]));
}

#[test]
fn sprite_edge_grows_by_one_pixel_within_the_padding() {
    let (atlas, mut list) = setup();
    let head = atlas.part("body.head").expect("part");
    list.sprite(&atlas, head, [0.0, 0.0], 0.0, [1.0, 1.0]);
    assert!(near(list.vertices()[0].pos, [-11.0, -21.0]));
    list.begin(View { zoom: 0.01, ..VIEW });
    list.sprite(&atlas, head, [0.0, 0.0], 0.0, [1.0, 1.0]);
    assert!(near(list.vertices()[0].pos, [-18.0, -28.0]));
}

#[test]
fn a_straight_ribbon_costs_one_quad_per_segment() {
    let (atlas, mut list) = setup();
    let tail = atlas.part("body.tail").expect("part");
    let line = [[0.0, 0.0], [120.0, 0.0], [200.0, 0.0]];
    list.ribbon(&atlas, tail, &line, [0.0, 200.0], |_| 1.0);
    // Two segments and the two ends of the part that stick out.
    assert_eq!(list.quads(), 4);
    let part = atlas.get(tail);
    list.begin(VIEW);
    list.ribbon_cut(&atlas, tail, &line, [50.0, 150.0], |_| 1.0);
    assert_eq!(list.quads(), 2);
    let v = list.vertices();
    assert!((v[0].uv[0] - part.uv(50.0, 0.0)[0]).abs() < 1e-6);
    assert!((v[1].uv[0] - part.uv(110.0, 0.0)[0]).abs() < 1e-6);
    assert!((v[7].uv[0] - part.uv(150.0, 0.0)[0]).abs() < 1e-6);
}

#[test]
fn a_ribbon_reaches_past_both_ends_of_a_bent_line() {
    let (atlas, mut list) = setup();
    let tail = atlas.part("body.tail").expect("part");
    list.ribbon(&atlas, tail, &[[0.0, 0.0], [100.0, 0.0], [100.0, 100.0]], [0.0, 200.0], |_| 1.0);
    let v = list.vertices();
    let left = v.iter().map(|v| v.pos[0]).fold(f32::MAX, f32::min);
    let bottom = v.iter().map(|v| v.pos[1]).fold(f32::MIN, f32::max);
    assert!((left + 10.0).abs() < 1e-3 && (bottom - 110.0).abs() < 1e-3, "{left} {bottom}");
}

/// Twice the signed area of a triangle.
fn turn(a: &Vertex, b: &Vertex, c: &Vertex) -> f32 {
    (b.pos[0] - a.pos[0]) * (c.pos[1] - a.pos[1]) - (b.pos[1] - a.pos[1]) * (c.pos[0] - a.pos[0])
}

#[test]
fn a_ribbon_bent_tighter_than_its_width_never_folds_over() {
    const WIDE: &str = r#"(size: (1024, 1024), padding: 16, pages: ["a.png"], parts: {
        "limb": (at: (16, 16), bounds: (0.0, -80.0, 340.0, 80.0)),
    })"#;
    let atlas = Atlas::parse(WIDE).expect("valid atlas");
    let limb = atlas.part("limb").expect("part");
    // A knee: two straight bones joined by a short curve.
    let line = [
        [0.0, 0.0], [60.0, 60.0], [100.0, 100.0], [115.0, 120.0], [120.0, 145.0], [115.0, 170.0], [100.0, 190.0],
        [60.0, 230.0], [0.0, 290.0],
    ];
    for flip in [1.0, -1.0] {
        let mut list = DrawList::new();
        list.begin(VIEW);
        list.ribbon(&atlas, limb, &line.map(|[x, y]| [x * flip, y]), [0.0, 340.0], |_| 1.0);
        for (i, q) in list.vertices().chunks(4).enumerate() {
            let (a, b) = (turn(&q[0], &q[1], &q[2]), turn(&q[2], &q[1], &q[3]));
            assert!(a >= -0.5 && b >= -0.5, "quad {i} of the {flip} bend is folded: {a} {b}");
        }
    }
}

#[test]
fn ribbon_of_a_collapsed_line_draws_nothing() {
    let (atlas, mut list) = setup();
    let tail = atlas.part("body.tail").expect("part");
    list.ribbon(&atlas, tail, &[], [0.0, 200.0], |_| 1.0);
    list.ribbon(&atlas, tail, &[[1.0, 1.0]], [0.0, 200.0], |_| 1.0);
    list.ribbon(&atlas, tail, &[[1.0, 1.0]; 5], [0.0, 200.0], |_| 1.0);
    assert_eq!(list.quads(), 0);
}

#[test]
fn patch_covers_its_grid() {
    let (atlas, mut list) = setup();
    let head = atlas.part("body.head").expect("part");
    list.patch(&atlas, head, [3, 2], [-10.0, -20.0, 30.0, 40.0], |u, v| [u * 90.0, v * 60.0]);
    assert_eq!(list.quads(), 6);
    let v = list.vertices();
    assert!(near(v[0].pos, [0.0, 0.0]));
    assert!(near(v[23].pos, [90.0, 60.0]));
    assert!(near(v[5].pos, [60.0, 0.0]));
}

#[test]
fn stroke_has_one_quad_between_two_rows() {
    let (_, mut list) = setup();
    list.stroke(&[], 0.0, 1.0);
    let row = |x: f32| StrokeRow { at: [x, 0.0], half_width: 9.0, dryness: x / 100.0, length: x };
    list.stroke(&[row(0.0), row(50.0), row(100.0)], 3.0, 1.0);
    assert_eq!(list.quads(), 2);
    let v = list.vertices();
    assert!(near(v[0].pos, [0.0, -10.0]) && near(v[2].pos, [0.0, 10.0]));
    assert!((v[0].uv[1] + 10.0 / 9.0).abs() < 1e-5);
    assert_eq!((v[4].params[2], v[5].params[2]), (0.5, 1.0));
}

#[test]
fn text_uses_glyph_parts_and_advances() {
    let (atlas, mut list) = setup();
    let width = list.text(&atlas, "A é", [0.0, 0.0], 50.0, Align::Left);
    assert!((width - 75.0).abs() < 1e-3);
    assert_eq!(list.quads(), 2);
    assert!(near(painted(&list.vertices()[4..], &atlas, "t.é", 0.0, 0.0), [47.0, 0.0]));

    list.begin(VIEW);
    list.text(&atlas, "A", [10.0, 0.0], 100.0, Align::Right);
    assert!(near(painted(list.vertices(), &atlas, "t.A", 0.0, 0.0), [-54.0, 0.0]));
}

#[test]
fn quads_outside_the_view_or_broken_are_dropped() {
    let (atlas, mut list) = setup();
    let head = atlas.part("body.head").expect("part");
    list.sprite(&atlas, head, [1320.0, 0.0], 0.0, [1.0, 1.0]);
    list.sprite(&atlas, head, [f32::NAN, 0.0], 0.0, [1.0, 1.0]);
    list.circle([0.0, 0.0], f32::NAN, [1.0; 4]);
    list.circle([0.0, 0.0], 0.0, [1.0; 4]);
    list.alpha = 0.0;
    list.sprite(&atlas, head, [0.0, 0.0], 0.0, [1.0, 1.0]);
    assert_eq!(list.quads(), 0);
    list.alpha = 1.0;
    list.sprite(&atlas, head, [1285.0, 0.0], 0.0, [1.0, 1.0]);
    assert_eq!(list.quads(), 1);
}

#[test]
fn a_zero_sized_window_is_harmless() {
    let (atlas, mut list) = setup();
    list.begin(View { size: [0.0, 0.0], ..VIEW });
    list.screen(Mode::Paper, [-1.0, 1.0], 1.0, 0.0);
    list.fill([0.0; 3]);
    list.text(&atlas, "A", [0.0, 0.0], 50.0, Align::Center);
    list.stroke(&[StrokeRow::default(); 3], 0.0, 1.0);
    assert!(list.vertices().iter().all(|v| v.pos.iter().chain(&v.uv).all(|x| x.is_finite())));
}

#[test]
fn screen_quads_ignore_the_transform() {
    let (_, mut list) = setup();
    list.transform = Transform::new([500.0, 0.0], 30.0, [2.0, 2.0]);
    list.screen(Mode::Paper, [-1.0, 1.0], 1.0, 0.0);
    assert!(near(list.vertices()[0].pos, [-1280.0, -720.0]));
    assert!(near(list.vertices()[3].pos, [1280.0, 720.0]));
}

#[test]
fn begin_resets_the_brush_and_keeps_the_pigments_and_the_capacity() {
    let (atlas, mut list) = setup();
    let head = atlas.part("body.head").expect("part");
    list.pigments[0] = pigment::PLUM;
    for _ in 0..20_000 {
        list.sprite(&atlas, head, [0.0, 0.0], 0.0, [1.0, 1.0]);
    }
    (list.alpha, list.negative, list.pigment) = (0.5, 1.0, 3);
    let before = list.vertices().as_ptr();
    list.begin(VIEW);
    assert_eq!((list.alpha, list.negative, list.pigment, list.quads()), (1.0, 0.0, 0, 0));
    assert_eq!(list.pigments[0], pigment::PLUM);
    for _ in 0..20_000 {
        list.sprite(&atlas, head, [0.0, 0.0], 0.0, [1.0, 1.0]);
    }
    assert_eq!(before, list.vertices().as_ptr());
}

#[test]
fn view_framing_does_not_depend_on_the_resolution() {
    let small = View { size: [1280.0, 720.0], ..VIEW };
    assert_eq!(small.half_extent(), VIEW.half_extent());
    assert_eq!(small.to_screen([0.0, 0.0]), [640.0, 360.0]);
}

#[test]
fn a_narrow_window_keeps_the_full_width_in_view() {
    let square = View { size: [1280.0, 1280.0], ..VIEW };
    assert_eq!(square.half_extent(), [1280.0, 1280.0]);
    let wide = View { size: [5120.0, 1440.0], ..VIEW };
    assert_eq!(wide.half_extent(), [2560.0, 720.0]);
}

#[test]
fn transforms_compose() {
    let outer = Transform::new([5.0, 6.0], 30.0, [2.0, -1.0]);
    let inner = Transform::new([-3.0, 8.0], -70.0, [0.5, 4.0]);
    let p = [1.5, -2.5];
    assert!(near(outer.then_inner(&inner).apply(p), outer.apply(inner.apply(p))));
}
