//! Rebuild every platform icon from the same glove as the live pointer.
//! Run with `cargo run --locked --example icons` at the repository root.
use anyhow::{Context, Result};
use image::{
    ExtendedColorType,
    codecs::ico::{IcoEncoder, IcoFrame},
};
use resvg::{
    tiny_skia::{Pixmap, Transform},
    usvg,
};
use std::fs;

fn svg() -> Result<String> {
    // The icon uses the pointer’s paths and gradients with a shorter stick.
    let (_, hand) = include_str!("../assets/hand.svg")
        .split_once(r#"<defs id="pointer">"#)
        .context("Missing pointer definitions")?;
    let (definitions, _) = hand
        .split_once("</defs>")
        .context("Unclosed pointer definitions")?;
    // Use SVG 1.1 references for desktop icon loaders that require them.
    Ok(include_str!("../assets/icon.svg.in")
        .replace("<!-- pointer definitions -->", definitions.trim())
        .replace("<use href=", "<use xlink:href="))
}

fn main() -> Result<()> {
    let source = svg()?;
    let tree = usvg::Tree::from_str(&source, &usvg::Options::default())?;
    let render = |size| -> Result<Vec<u8>> {
        let scale = size as f32 / tree.size().width();
        let mut pixels = Pixmap::new(size, size).context("Invalid icon size")?;
        resvg::render(
            &tree,
            Transform::from_scale(scale, scale),
            &mut pixels.as_mut(),
        );
        Ok(pixels.encode_png()?)
    };
    if let Some(output) = std::env::args_os().nth(1) {
        let output = std::path::PathBuf::from(output);
        fs::create_dir_all(&output)?;
        for size in [44, 50, 150] {
            fs::write(output.join(format!("Logo{size}.png")), render(size)?)?;
        }
        return Ok(());
    }
    fs::write("assets/icon.svg", source)?;
    fs::write("assets/icon-1024.png", render(1024)?)?;
    let mut frames = Vec::new();
    for size in [16, 20, 24, 32, 40, 48, 64, 96, 128, 256] {
        frames.push(IcoFrame::with_encoded(
            render(size)?,
            size,
            size,
            ExtendedColorType::Rgba8,
        )?);
    }
    IcoEncoder::new(fs::File::create("assets/icon.ico")?).encode_images(&frames)?;
    Ok(())
}
