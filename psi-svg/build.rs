use image::imageops::FilterType;
use std::{
    error::Error,
    fs::File,
    io::Read,
    path::{Path, PathBuf},
};
use zip::ZipArchive;

fn kra_to_png(input: &Path, output: &Path, resize: u32) -> Result<(), Box<dyn Error>> {
    let mut buf = Vec::new();
    ZipArchive::new(File::open(input)?)?
        .by_name("mergedimage.png")?
        .read_to_end(&mut buf)?;
    image::load_from_memory(&buf)?
        .resize_exact(resize, resize, FilterType::Lanczos3)
        .save(output)?;
    Ok(())
}

fn main() -> Result<(), Box<dyn Error>> {
    let out_dir = PathBuf::from(std::env::var("OUT_DIR")?);

    let texture_dir = Path::new("assets/terrain-textures");
    let convert_texture = |basename| {
        kra_to_png(
            &texture_dir.join(basename).with_extension("kra"),
            &out_dir.join(basename).with_extension("png"),
            256,
        )
    };
    convert_texture("jungle")?;
    convert_texture("mountain")?;
    convert_texture("sands")?;
    convert_texture("wetlands")?;
    convert_texture("ocean")?;

    Ok(())
}
