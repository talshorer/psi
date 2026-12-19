use std::{error::Error, path::PathBuf};

mod edge;

fn main() -> Result<(), Box<dyn Error>> {
    let out_dir = PathBuf::from(std::env::var("OUT_DIR")?);
    edge::generate_edge_curve(&out_dir)?;
    Ok(())
}
