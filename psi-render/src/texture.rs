use std::borrow::Cow;

use psi_svg::texture::LandTextureBlobs;

#[derive(Default)]
pub struct PsiRenderTextureConfig<'a> {
    pub jungle: Option<Cow<'a, [u8]>>,
    pub mountain: Option<Cow<'a, [u8]>>,
    pub sands: Option<Cow<'a, [u8]>>,
    pub wetlands: Option<Cow<'a, [u8]>>,
    pub ocean: Option<Cow<'a, [u8]>>,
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
