use std::env;
use std::fs;
use std::path::{Path, PathBuf};

fn main() {
    println!("cargo:rerun-if-changed=assets/icon.svg");

    let svg_data = fs::read("assets/icon.svg").expect("failed to read assets/icon.svg");
    let options = resvg::usvg::Options::default();
    let tree =
        resvg::usvg::Tree::from_data(&svg_data, &options).expect("failed to parse assets/icon.svg");

    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR not set"));
    write_window_icon_rgba(&tree, &out_dir);

    #[cfg(windows)]
    embed_windows_resources(&tree, &out_dir);
}

fn render_pixmap(tree: &resvg::usvg::Tree, size: u32) -> resvg::tiny_skia::Pixmap {
    let mut pixmap =
        resvg::tiny_skia::Pixmap::new(size, size).expect("failed to allocate icon pixmap");
    let svg_size = tree.size();
    let transform = resvg::tiny_skia::Transform::from_scale(
        size as f32 / svg_size.width(),
        size as f32 / svg_size.height(),
    );
    resvg::render(tree, transform, &mut pixmap.as_mut());
    pixmap
}

/// Pre-rasterizes `assets/icon.svg` to 128x128 straight RGBA so runtime doesn't need `resvg`.
fn write_window_icon_rgba(tree: &resvg::usvg::Tree, out_dir: &Path) {
    let pixmap = render_pixmap(tree, 128);
    let mut rgba = pixmap.take();

    // Convert premultiplied RGBA from tiny-skia to straight RGBA for window::icon::from_rgba.
    for px in rgba.as_chunks_mut::<4>().0 {
        let a = px[3] as u16;
        if a > 0 && a < 255 {
            px[0] = ((px[0] as u16 * 255 + a / 2) / a).min(255) as u8;
            px[1] = ((px[1] as u16 * 255 + a / 2) / a).min(255) as u8;
            px[2] = ((px[2] as u16 * 255 + a / 2) / a).min(255) as u8;
        }
    }

    fs::write(out_dir.join("icon.rgba"), rgba).expect("failed to write OUT_DIR/icon.rgba");
}

#[cfg(windows)]
fn embed_windows_resources(tree: &resvg::usvg::Tree, out_dir: &Path) {
    let sizes: &[u32] = &[16, 32, 48, 256];
    let mut png_frames: Vec<(u32, Vec<u8>)> = Vec::with_capacity(sizes.len());

    for &size in sizes {
        let pixmap = render_pixmap(tree, size);
        let png = pixmap.encode_png().expect("failed to encode icon frame as PNG");
        png_frames.push((size, png));
    }

    // Build a standard multi-frame ICO containing PNG payloads (supported on Windows Vista+).
    let count = png_frames.len() as u16;
    let header_len = 6 + (16 * png_frames.len());
    let total_payload: usize = png_frames.iter().map(|(_, p)| p.len()).sum();
    let mut ico = Vec::with_capacity(header_len + total_payload);

    // ICONDIR
    ico.extend_from_slice(&0u16.to_le_bytes()); // reserved
    ico.extend_from_slice(&1u16.to_le_bytes()); // type = ICO
    ico.extend_from_slice(&count.to_le_bytes());

    // ICONDIRENTRY table
    let mut offset = header_len as u32;
    for (size, png) in &png_frames {
        let dim = if *size >= 256 { 0u8 } else { *size as u8 };
        ico.push(dim); // width
        ico.push(dim); // height
        ico.push(0); // color count
        ico.push(0); // reserved
        ico.extend_from_slice(&1u16.to_le_bytes()); // planes
        ico.extend_from_slice(&32u16.to_le_bytes()); // bit count
        ico.extend_from_slice(&(png.len() as u32).to_le_bytes());
        ico.extend_from_slice(&offset.to_le_bytes());
        offset += png.len() as u32;
    }

    // PNG payloads
    for (_, png) in &png_frames {
        ico.extend_from_slice(png);
    }

    let ico_path = out_dir.join("icon.ico");
    fs::write(&ico_path, ico).expect("failed to write OUT_DIR/icon.ico");

    let mut res = winresource::WindowsResource::new();
    res.set_icon(ico_path.to_str().expect("valid utf-8 icon path"));
    res.set("ProductName", "Agent Manager");
    res.set(
        "FileDescription",
        "Desktop app to enable and disable globally installed agent skills, MCP servers, and plugins.",
    );
    res.set("LegalCopyright", "Copyright (c) 2026 Cássio A. Maciel");
    res.compile().expect("failed to compile Windows icon resource");
}
