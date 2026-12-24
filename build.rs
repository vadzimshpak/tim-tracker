use resvg::{tiny_skia, usvg};
use std::{env, error::Error, fs, path::PathBuf};

type BuildResult<T> = Result<T, Box<dyn Error>>;

fn main() -> BuildResult<()> {
    println!("cargo::rerun-if-changed=assets/tim.svg");
    let out = PathBuf::from(env::var("OUT_DIR")?);
    let tree = usvg::Tree::from_data(include_bytes!("assets/tim.svg"), &usvg::Options::default())?;
    fs::write(
        out.join("tray.rgba"),
        render(&tree, 32)?.take_demultiplied(),
    )?;
    if env::var("CARGO_CFG_TARGET_OS")? != "windows" {
        render(&tree, 512)?.save_png(out.join("tim.png"))?;
        return Ok(());
    }

    let mut icon = ico::IconDir::new(ico::ResourceType::Icon);
    for size in [16, 20, 24, 32, 40, 48, 64, 96, 128, 256] {
        let rgba = render(&tree, size)?.take_demultiplied();
        let image = ico::IconImage::from_rgba_data(size, size, rgba);
        icon.add_entry(ico::IconDirEntry::encode(&image)?);
    }
    let path = out.join("tim.ico");
    icon.write(fs::File::create(&path)?)?;
    let rc = out.join("tim.rc");
    let path = path.to_string_lossy().replace('\\', "/");
    fs::write(&rc, format!("1 ICON \"{path}\"\n"))?;
    embed_resource::compile_for(rc, ["tim"], embed_resource::NONE)
        .manifest_required()
        .map_err(|error| format!("Failed to embed TIM icon: {error:?}"))?;
    Ok(())
}

fn render(tree: &usvg::Tree, size: u32) -> BuildResult<tiny_skia::Pixmap> {
    let mut pixmap = tiny_skia::Pixmap::new(size, size).ok_or("Invalid icon size")?;
    let scale = size as f32 / tree.size().width();
    resvg::render(
        tree,
        tiny_skia::Transform::from_scale(scale, scale),
        &mut pixmap.as_mut(),
    );
    Ok(pixmap)
}
