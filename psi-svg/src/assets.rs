use std::{fmt::Write, io::Cursor};

use base64::{Engine as _, engine::general_purpose::STANDARD};
use euclid::{Length, Scale};
use psi_topology::layout::{SetupSymbol, Terrain};

use crate::{
    PixelScale,
    units::{Directive, Pixel},
};

pub(crate) fn write_defs(out: &mut impl Write, scale: PixelScale) -> std::fmt::Result {
    write_texture_defs(out, scale)?;
    write_setup_symbol_defs(out, scale)?;
    Ok(())
}

struct TexturePixel;

const TEXTURE_SCALE: Scale<f64, Directive, TexturePixel> = Scale::new(700.0);

fn write_texture_defs(out: &mut impl Write, scale: PixelScale) -> std::fmt::Result {
    let scale = TEXTURE_SCALE.inverse() * scale;
    write_texture_pattern(
        out,
        Terrain::Jungle,
        include_bytes!(concat!(env!("OUT_DIR"), "/jungle.png")),
        scale,
    )?;
    write_texture_pattern(
        out,
        Terrain::Mountain,
        include_bytes!(concat!(env!("OUT_DIR"), "/mountain.png")),
        scale,
    )?;
    write_texture_pattern(
        out,
        Terrain::Sands,
        include_bytes!(concat!(env!("OUT_DIR"), "/sands.png")),
        scale,
    )?;
    write_texture_pattern(
        out,
        Terrain::Wetlands,
        include_bytes!(concat!(env!("OUT_DIR"), "/wetlands.png")),
        scale,
    )?;
    write_texture_pattern(
        out,
        Terrain::Ocean,
        include_bytes!(concat!(env!("OUT_DIR"), "/ocean.png")),
        scale,
    )?;
    Ok(())
}

pub(crate) const fn terrain_url(terrain: Terrain) -> &'static str {
    match terrain {
        Terrain::Jungle => "texture-jungle",
        Terrain::Mountain => "texture-mountain",
        Terrain::Sands => "texture-sands",
        Terrain::Wetlands => "texture-wetlands",
        Terrain::Ocean => "texture-ocean",
    }
}

fn write_texture_pattern(
    out: &mut impl Write,
    terrain: Terrain,
    png: &[u8],
    scale: Scale<f64, TexturePixel, Pixel>,
) -> std::fmt::Result {
    let (pixel_width, pixel_height) = png_dimensions(png);
    let width = f64::from(pixel_width) * scale.get();
    let height = f64::from(pixel_height) * scale.get();
    let id = terrain_url(terrain);
    let data_uri = format!("data:image/png;base64,{}", STANDARD.encode(png));
    writeln!(
        out,
        r#"  <pattern id="{id}" patternUnits="userSpaceOnUse" x="0" y="0" width="{width}" height="{height}">\n"#
    )?;
    writeln!(
        out,
        r#"    <image x="0" y="0" width="{width}" height="{height}" href="{data_uri}" />\n"#
    )?;
    writeln!(out, "  </pattern>")
}

pub(crate) const SETUP_SYMBOL_SCALE: Length<f64, Directive> = Length::new(1.0 / 20.0);

fn write_setup_symbol_defs(out: &mut impl Write, scale: PixelScale) -> std::fmt::Result {
    let length = SETUP_SYMBOL_SCALE * scale;
    write_setup_symbol_def(
        out,
        SetupSymbol::Dahan,
        include_bytes!("../assets/setup-symbols/dahan.png"),
        length,
    )?;
    write_setup_symbol_def(
        out,
        SetupSymbol::Town,
        include_bytes!("../assets/setup-symbols/town.png"),
        length,
    )?;
    write_setup_symbol_def(
        out,
        SetupSymbol::City,
        include_bytes!("../assets/setup-symbols/city.png"),
        length,
    )?;
    write_setup_symbol_def(
        out,
        SetupSymbol::Blight,
        include_bytes!("../assets/setup-symbols/blight.png"),
        length,
    )?;
    write_setup_symbol_def(
        out,
        SetupSymbol::Beasts,
        include_bytes!("../assets/setup-symbols/beasts.png"),
        length,
    )?;
    write_setup_symbol_def(
        out,
        SetupSymbol::Disease,
        include_bytes!("../assets/setup-symbols/disease.png"),
        length,
    )?;
    Ok(())
}

pub(crate) const fn setup_symbol_url(symbol: SetupSymbol) -> &'static str {
    match symbol {
        SetupSymbol::Dahan => "setup-dahan",
        SetupSymbol::Town => "setup-town",
        SetupSymbol::City => "setup-city",
        SetupSymbol::Blight => "setup-blight",
        SetupSymbol::Beasts => "setup-beasts",
        SetupSymbol::Disease => "setup-disease",
    }
}

fn write_setup_symbol_def(
    out: &mut impl Write,
    symbol: SetupSymbol,
    png: &[u8],
    length: Length<f64, Pixel>,
) -> std::fmt::Result {
    let width = length.get();
    let height = length.get();
    let id = setup_symbol_url(symbol);
    let data_uri = format!("data:image/png;base64,{}", STANDARD.encode(png));
    writeln!(
        out,
        r#"  <image id="{id}" href="{data_uri}" width="{width}" height="{height}"/>"#
    )?;
    Ok(())
}

fn png_dimensions(png: &[u8]) -> (u32, u32) {
    let decoder = png::Decoder::new(Cursor::new(png));
    let reader = decoder
        .read_info()
        .expect("failed to read terrain texture PNG header");
    let info = reader.info();
    (info.width, info.height)
}
