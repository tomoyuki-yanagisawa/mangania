use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use resvg::tiny_skia::{Pixmap, Transform};
use resvg::usvg;

const SIZES: [u32; 7] = [16, 24, 32, 48, 64, 128, 256];

// The title bar draws the small window icon at 16 logical pixels and scales it
// for high-DPI monitors, so 32 px matches winit's recommendation. The taskbar
// uses ICON_BIG, where 256 px is the ceiling winit documents.
const TITLEBAR_ICON_SIZE: u32 = 32;
const TASKBAR_ICON_SIZE: u32 = 256;

// The Windows icon is rendered from assets/icon.svg so no binary file needs to be tracked.
fn main() {
    println!("cargo:rerun-if-changed=assets/icon.svg");

    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    // The CLI-only build has no window, so it does not need an embedded icon.
    if env::var_os("CARGO_FEATURE_GUI").is_none() {
        return;
    }

    let svg = fs::read_to_string("assets/icon.svg").expect("read assets/icon.svg");
    let tree = usvg::Tree::from_str(&svg, &usvg::Options::default()).expect("parse icon SVG");
    let source = tree.size();
    assert_eq!(source.width(), source.height(), "icon must be square");

    let out_dir = PathBuf::from(env::var_os("OUT_DIR").expect("OUT_DIR is set"));
    let icon_path = out_dir.join("mangania.ico");
    write_icon(&tree, &icon_path);

    // The icon embedded in the exe only covers Explorer. The live window needs
    // its own RGBA icon, which winit converts to an HICON.
    write_rgba(&tree, &out_dir, "titlebar", TITLEBAR_ICON_SIZE);
    write_rgba(&tree, &out_dir, "taskbar", TASKBAR_ICON_SIZE);

    winresource::WindowsResource::new()
        .set_icon(icon_path.to_str().expect("icon path is UTF-8"))
        .compile()
        .expect("failed to embed the Windows icon");
}

fn write_icon(tree: &usvg::Tree, path: &Path) {
    let mut icons = ico::IconDir::new(ico::ResourceType::Icon);
    for size in SIZES {
        let image = icon_image(tree, size);
        let entry = if size == TASKBAR_ICON_SIZE {
            ico::IconDirEntry::encode_as_png(&image)
        } else {
            ico::IconDirEntry::encode_as_bmp(&image)
        };
        icons.add_entry(entry.expect("encode icon frame"));
    }

    let mut file = fs::File::create(path).expect("create icon");
    icons.write(&mut file).expect("write icon");
}

fn icon_image(tree: &usvg::Tree, size: u32) -> ico::IconImage {
    ico::IconImage::from_rgba_data(size, size, rgba(tree, size))
}

fn write_rgba(tree: &usvg::Tree, out_dir: &Path, name: &str, size: u32) {
    fs::write(
        out_dir.join(format!("mangania-{name}.rgba")),
        rgba(tree, size),
    )
    .expect("write window icon");
}

fn rgba(tree: &usvg::Tree, size: u32) -> Vec<u8> {
    let pixmap = render_pixmap(tree, size);
    let mut rgba = Vec::with_capacity((size * size * 4) as usize);
    for pixel in pixmap.pixels() {
        let color = pixel.demultiply();
        rgba.extend_from_slice(&[color.red(), color.green(), color.blue(), color.alpha()]);
    }
    rgba
}

fn render_pixmap(tree: &usvg::Tree, size: u32) -> Pixmap {
    let mut pixmap = Pixmap::new(size, size).expect("allocate icon frame");
    let scale = size as f32 / tree.size().width();
    resvg::render(
        tree,
        Transform::from_scale(scale, scale),
        &mut pixmap.as_mut(),
    );
    pixmap
}
