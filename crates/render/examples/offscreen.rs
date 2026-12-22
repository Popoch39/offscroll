//! Draws the test scene without a window and writes it as a PNG.
//!
//! cargo run -p render --example offscreen -- out.png [--size 2560x1440] [--time 1.5] [--negative] [--assets assets]

mod support;

use std::path::PathBuf;

use draw::DrawList;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut out = None;
    let mut size = [2560, 1440];
    let mut time = 1.5;
    let mut negative = 0.0;
    let mut assets = PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets"));
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        let mut value = || args.next().ok_or(format!("{arg} needs a value"));
        match arg.as_str() {
            "--size" => {
                let value = value()?;
                let (w, h) = value.split_once('x').ok_or("--size expects WIDTHxHEIGHT")?;
                size = [w.parse()?, h.parse()?];
            }
            "--time" => time = value()?.parse()?,
            "--assets" => assets = value()?.into(),
            "--negative" => negative = 1.0,
            _ => out = Some(PathBuf::from(arg)),
        }
    }
    let out = out.ok_or("usage: offscreen out.png [--size 2560x1440] [--time 1.5] [--negative] [--assets assets]")?;

    let (atlas, mut renderer) = support::open(&assets, size)?;
    let mut list = DrawList::new();
    support::scene::Scene::new(&atlas).draw(&atlas, &mut list, size.map(|v| v as f32), time);
    list.negative = negative;
    support::block_on(renderer.capture(&list))?.write_png(&out)?;
    println!("{}: {} quads", out.display(), list.quads());
    Ok(())
}
