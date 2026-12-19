use std::{error::Error, path::PathBuf};

mod texture;

fn main() -> Result<(), Box<dyn Error>> {
    let out_dir = PathBuf::from(std::env::var("OUT_DIR")?);
    texture::generate_textures(&out_dir)?;
    Ok(())
}
