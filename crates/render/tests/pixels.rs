//! Draws small scenes on the real GPU and looks at the pixels. Needs a Vulkan driver; a software one is enough.

#[path = "../examples/support/block_on.rs"]
mod block_on;

use block_on::block_on;
use draw::{Atlas, DrawList, Mode, StrokeRow, View, pigment};
use render::{AtlasImage, Image, Renderer};

/// Two parts, exactly two paddings apart: solid ink and solid pigment, both painted up to their very edge.
const ATLAS: &str = r#"(size: (256, 256), padding: 16, pages: ["0", "1"], parts: {
    "ink": (at: (16, 16), bounds: (-32, -32, 32, 32)),
    "pigment": (at: (112, 16), bounds: (-32, -32, 32, 32)),
    "second": (page: 1, at: (16, 16), bounds: (-32, -32, 32, 32)),
})"#;

const SIZE: [u32; 2] = [320, 180];
/// One paint unit per pixel.
const ZOOM: f32 = 8.0;

fn setup(size: [u32; 2]) -> (Atlas, Renderer, DrawList) {
    let atlas = Atlas::parse(ATLAS).expect("valid atlas");
    let page = |parts: &[([u32; 2], [u8; 4])]| {
        let mut rgba = [0, 0, 0, 255].repeat(256 * 256);
        for (at, color) in parts {
            for y in at[1]..at[1] + 64 {
                for x in at[0]..at[0] + 64 {
                    let i = (y * 256 + x) as usize * 4;
                    rgba[i..i + 4].copy_from_slice(color);
                }
            }
        }
        Image { size: [256, 256], rgba }
    };
    let ink = [0, 255, 255, 255];
    let pigment = [255, 10, 255, 255];
    let pages = vec![page(&[([16, 16], ink), ([112, 16], pigment)]), page(&[([16, 16], pigment)])];
    let image = AtlasImage::from_pages(&atlas, pages).expect("pages match the atlas");
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle_from_env());
    let renderer = block_on(Renderer::new(&instance, None, size, &image)).expect("a graphics device");
    (atlas, renderer, DrawList::new())
}

fn view(size: [u32; 2], zoom: f32) -> View {
    View { center: [0.0, 0.0], zoom, size: size.map(|v| v as f32), time: 0.0 }
}

fn capture(renderer: &mut Renderer, list: &DrawList) -> Image {
    block_on(renderer.capture(list)).expect("captured")
}

fn luma(p: [u8; 4]) -> u32 {
    (u32::from(p[0]) + u32::from(p[1]) + u32::from(p[2])) / 3
}

fn mean(image: &Image) -> [f32; 3] {
    let count = (image.rgba.len() / 4) as f32;
    [0, 1, 2].map(|c| image.rgba.iter().skip(c).step_by(4).map(|&v| f32::from(v)).sum::<f32>() / count)
}

#[test]
fn an_empty_frame_is_bare_paper_and_its_negative_is_night() {
    let (_, mut renderer, mut list) = setup(SIZE);
    list.begin(view(SIZE, ZOOM));
    let paper = capture(&mut renderer, &list);
    assert_eq!(paper.size, SIZE);
    assert!(paper.rgba.iter().skip(3).step_by(4).all(|&a| a == 255));
    let [r, g, b] = mean(&paper);
    assert!((r - 233.0).abs() < 9.0 && (g - 225.0).abs() < 9.0 && (b - 208.0).abs() < 9.0, "{r} {g} {b}");
    list.negative = 1.0;
    let [r, g, b] = mean(&capture(&mut renderer, &list));
    assert!(r < 18.0 && g < 18.0 && b < 18.0, "{r} {g} {b}");
}

#[test]
fn a_sheet_of_paper_first_changes_nothing() {
    let (atlas, mut renderer, mut list) = setup(SIZE);
    let ink = atlas.part("ink").expect("part");
    let mut frames = Vec::new();
    for sheet in [false, true] {
        list.begin(view(SIZE, ZOOM));
        if sheet {
            list.screen(Mode::Paper, [-1.0, 1.0], 1.0, 0.0);
        }
        list.sprite(&atlas, ink, [0.0, 0.0], 0.0, [1.0, 1.0]);
        frames.push(capture(&mut renderer, &list));
    }
    assert_eq!(frames[0], frames[1]);
}

#[test]
fn a_sprite_lands_on_its_exact_pixels() {
    let (atlas, mut renderer, mut list) = setup(SIZE);
    list.begin(view(SIZE, ZOOM));
    let ink = atlas.part("ink").expect("part");
    list.sprite(&atlas, ink, [-60.0, 20.0], 0.0, [1.0, 1.0]);
    let image = capture(&mut renderer, &list);
    // Centre at pixel (100, 110), 32 pixels each way.
    for (x, y, dark) in [(100, 110, true), (69, 110, true), (130, 110, true), (100, 79, true), (100, 140, true)]
        .into_iter()
        .chain([(66, 110, false), (133, 110, false), (100, 76, false), (100, 143, false), (220, 70, false)])
    {
        assert_eq!(luma(image.pixel(x, y)) < 40, dark, "pixel {x}, {y}: {:?}", image.pixel(x, y));
    }
}

#[test]
fn later_quads_cover_earlier_ones_and_pages_do_not_mix() {
    let (atlas, mut renderer, mut list) = setup(SIZE);
    let [ink, second] = ["ink", "second"].map(|n| atlas.part(n).expect("part"));
    list.begin(view(SIZE, ZOOM));
    list.pigments[0] = pigment::CINNABAR;
    list.sprite(&atlas, ink, [-20.0, 0.0], 0.0, [1.0, 1.0]);
    list.sprite(&atlas, second, [20.0, 0.0], 0.0, [1.0, 1.0]);
    let image = capture(&mut renderer, &list);
    let [r, g, _, _] = image.pixel(160, 90);
    assert!(r > 150 && g < 60, "pigment on top: {:?}", image.pixel(160, 90));
    assert!(luma(image.pixel(120, 90)) < 40);
}

#[test]
fn small_parts_do_not_pick_up_their_neighbours() {
    let (atlas, mut renderer, mut list) = setup(SIZE);
    let ink = atlas.part("ink").expect("part");
    list.pigments[0] = pigment::CINNABAR;
    for scale in [0.5, 0.25, 0.12, 0.05] {
        list.begin(view(SIZE, ZOOM));
        for i in 0..200 {
            let at = [(i % 20) as f32 * 15.3 - 145.0, (i / 20) as f32 * 16.7 - 75.0];
            list.sprite(&atlas, ink, at, i as f32 * 7.0, [scale, scale]);
        }
        let image = capture(&mut renderer, &list);
        // Ink over paper stays grey: any red tint comes from the pigment part next to it.
        for (i, p) in image.rgba.chunks(4).enumerate() {
            let tint = f32::from(p[0]) - f32::from(p[1]) * 0.941 / 0.91;
            assert!(tint < 6.0, "scale {scale}, pixel {i} is tinted: {p:?}");
        }
    }
}

#[test]
fn a_rotated_edge_is_smooth() {
    let (atlas, mut renderer, mut list) = setup(SIZE);
    let ink = atlas.part("ink").expect("part");
    list.begin(view(SIZE, ZOOM));
    let bare = capture(&mut renderer, &list);
    for scale in [0.4, 1.0, 2.5] {
        list.begin(view(SIZE, ZOOM));
        list.sprite(&atlas, ink, [0.0, 0.0], 11.0, [scale, scale]);
        let image = capture(&mut renderer, &list);
        // Height of the top edge in each column, in fractions of a pixel. A staircase would jump by whole pixels.
        let edge =
            |x: u32| -> f32 { (0..90).map(|y| luma(image.pixel(x, y)) as f32 / luma(bare.pixel(x, y)) as f32).sum() };
        let slope = 11f32.to_radians().tan();
        for x in 152..168 {
            let step = edge(x + 1) - edge(x);
            assert!((step - slope).abs() < 0.13, "scale {scale}, column {x}: the edge moves by {step}, not {slope}");
        }
    }
}

#[test]
fn hairline_strokes_stay_unbroken() {
    let (_, mut renderer, mut list) = setup(SIZE);
    list.begin(view(SIZE, ZOOM));
    let rows: Vec<StrokeRow> = (0..30)
        .map(|i| StrokeRow {
            at: [i as f32 * 10.0 - 145.0, i as f32 * 3.1 - 45.0],
            half_width: 0.3,
            dryness: -1.0,
            length: i as f32 * 10.5,
        })
        .collect();
    list.stroke(&rows, 0.0, 1.0);
    let line = capture(&mut renderer, &list);
    list.begin(view(SIZE, ZOOM));
    let bare = capture(&mut renderer, &list);
    for x in 20..300 {
        let ink: u32 = (0..SIZE[1]).map(|y| luma(bare.pixel(x, y)).saturating_sub(luma(line.pixel(x, y)))).sum();
        assert!(ink > 40, "gap at column {x}: {ink}");
    }
}

#[test]
fn a_frame_larger_than_the_buffers_is_drawn_whole() {
    let (atlas, mut renderer, mut list) = setup(SIZE);
    let ink = atlas.part("ink").expect("part");
    list.begin(view(SIZE, ZOOM));
    for _ in 0..30_000 {
        list.circle([-100.0, 0.0], 2.0, [1.0, 0.0, 0.0, 1.0]);
    }
    list.sprite(&atlas, ink, [80.0, 0.0], 0.0, [1.0, 1.0]);
    let image = capture(&mut renderer, &list);
    assert!(luma(image.pixel(240, 90)) < 40);
    assert_eq!(renderer.check(), Ok(()));
}

#[test]
fn resizing_works_at_any_size() {
    let (atlas, mut renderer, mut list) = setup([0, 0]);
    let ink = atlas.part("ink").expect("part");
    for size in [[0, 0], [1, 1], [333, 77], [0, 50], [1281, 721], [64, 64]] {
        renderer.resize(size);
        list.begin(view(size, 1.0));
        list.screen(Mode::Paper, [-1.0, 1.0], 1.0, 0.0);
        list.sprite(&atlas, ink, [0.0, 0.0], 0.0, [30.0, 30.0]);
        let image = capture(&mut renderer, &list);
        assert_eq!(image.size, size);
        assert_eq!(image.rgba.len(), (size[0] * size[1] * 4) as usize);
        if size[0] > 0 && size[1] > 0 {
            assert!(luma(image.pixel(size[0] / 2, size[1] / 2)) < 40, "{size:?}");
        }
    }
    assert_eq!(renderer.check(), Ok(()));
}

#[test]
fn the_gpu_time_is_measured_when_supported() {
    let (_, mut renderer, mut list) = setup(SIZE);
    list.begin(view(SIZE, ZOOM));
    for _ in 0..20 {
        capture(&mut renderer, &list);
    }
    let supported = renderer.device().features().contains(wgpu::Features::TIMESTAMP_QUERY);
    let time = renderer.gpu_time();
    assert_eq!(time.is_some(), supported);
    assert!(time.is_none_or(|t| t.as_millis() < 500));
}

#[test]
fn atlas_pages_must_match_the_atlas() {
    let atlas = Atlas::parse(ATLAS).expect("valid atlas");
    let small = Image { size: [128, 256], rgba: vec![0; 128 * 256 * 4] };
    assert!(AtlasImage::from_pages(&atlas, vec![small]).is_err());
    assert!(AtlasImage::from_pages(&atlas, vec![]).is_err());
    assert!(AtlasImage::load(&atlas, std::path::Path::new("/nonexistent")).is_err());
}
