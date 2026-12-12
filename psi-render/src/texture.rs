use std::io::Cursor;
use std::{borrow::Cow, fmt::Write as _};

use base64::{Engine as _, engine::general_purpose::STANDARD};
use euclid::Scale;
use psi_topology::layout::Terrain;

use crate::PixelScale;
use crate::units::{Pixel, UnitSquare};

struct TexturePixel;

const TEXTURE_SCALE: Scale<f64, UnitSquare, TexturePixel> = Scale::new(700.0);

#[derive(Default)]
pub struct PsiRenderTextureConfig<'a> {
    pub jungle: Option<Cow<'a, [u8]>>,
    pub mountain: Option<Cow<'a, [u8]>>,
    pub sands: Option<Cow<'a, [u8]>>,
    pub wetlands: Option<Cow<'a, [u8]>>,
    pub ocean: Option<Cow<'a, [u8]>>,
}

pub(crate) struct LandTextureBlobs<'a> {
    pub jungle: Cow<'a, [u8]>,
    pub mountain: Cow<'a, [u8]>,
    pub sands: Cow<'a, [u8]>,
    pub wetlands: Cow<'a, [u8]>,
    pub ocean: Cow<'a, [u8]>,
}

impl<'a> PsiRenderTextureConfig<'a> {
    const DEFAULTS: LandTextureBlobs<'static> = LandTextureBlobs {
        jungle: Cow::Borrowed(include_bytes!(concat!(env!("OUT_DIR"), "/jungle.png"))),
        mountain: Cow::Borrowed(include_bytes!(concat!(env!("OUT_DIR"), "/mountain.png"))),
        sands: Cow::Borrowed(include_bytes!(concat!(env!("OUT_DIR"), "/sands.png"))),
        wetlands: Cow::Borrowed(include_bytes!(concat!(env!("OUT_DIR"), "/wetlands.png"))),
        ocean: Cow::Borrowed(include_bytes!(concat!(env!("OUT_DIR"), "/ocean.png"))),
    };

    pub(crate) fn blobs(self) -> LandTextureBlobs<'a> {
        LandTextureBlobs {
            jungle: self.jungle.unwrap_or(Self::DEFAULTS.jungle),
            mountain: self.mountain.unwrap_or(Self::DEFAULTS.mountain),
            sands: self.sands.unwrap_or(Self::DEFAULTS.sands),
            wetlands: self.wetlands.unwrap_or(Self::DEFAULTS.wetlands),
            ocean: self.ocean.unwrap_or(Self::DEFAULTS.ocean),
        }
    }
}

impl<'a> LandTextureBlobs<'a> {
    pub(crate) fn write_defs(&self, out: &mut String, scale: PixelScale) -> std::fmt::Result {
        let scale = TEXTURE_SCALE.inverse() * scale;
        write_texture_pattern(out, "jungle", self.jungle.as_ref(), scale)?;
        write_texture_pattern(out, "mountain", self.mountain.as_ref(), scale)?;
        write_texture_pattern(out, "sands", self.sands.as_ref(), scale)?;
        write_texture_pattern(out, "wetlands", self.wetlands.as_ref(), scale)?;
        write_texture_pattern(out, "ocean", self.ocean.as_ref(), scale)?;
        Ok(())
    }
}

pub(crate) const fn fill(terrain: Terrain) -> &'static str {
    match terrain {
        Terrain::Jungle => "url(#texture-jungle)",
        Terrain::Mountain => "url(#texture-mountain)",
        Terrain::Sands => "url(#texture-sands)",
        Terrain::Wetlands => "url(#texture-wetlands)",
        Terrain::Ocean => "url(#texture-ocean)",
    }
}

fn write_texture_pattern(
    out: &mut String,
    id: &str,
    png: &[u8],
    scale: Scale<f64, TexturePixel, Pixel>,
) -> std::fmt::Result {
    let (pixel_width, pixel_height) = png_dimensions(png);
    let width = f64::from(pixel_width) * scale.get();
    let height = f64::from(pixel_height) * scale.get();
    let data_uri = format!("data:image/png;base64,{}", STANDARD.encode(png));
    writeln!(
        out,
        r#"  <pattern id="texture-{id}" patternUnits="userSpaceOnUse" x="0" y="0" width="{width}" height="{height}">\n"#
    )?;
    writeln!(
        out,
        r#"    <image x="0" y="0" width="{width}" height="{height}" href="{data_uri}" />\n"#
    )?;
    writeln!(out, "  </pattern>")
}

fn png_dimensions(png: &[u8]) -> (u32, u32) {
    let decoder = png::Decoder::new(Cursor::new(png));
    let reader = decoder
        .read_info()
        .expect("failed to read terrain texture PNG header");
    let info = reader.info();
    (info.width, info.height)
}
