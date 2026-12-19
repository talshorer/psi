use std::borrow::Cow;

use psi_svg::texture::LandTextureBlobs;

pub(crate) static BLOBS: LandTextureBlobs<'static> = LandTextureBlobs {
    jungle: Cow::Borrowed(include_bytes!(concat!(env!("OUT_DIR"), "/jungle.png"))),
    mountain: Cow::Borrowed(include_bytes!(concat!(env!("OUT_DIR"), "/mountain.png"))),
    sands: Cow::Borrowed(include_bytes!(concat!(env!("OUT_DIR"), "/sands.png"))),
    wetlands: Cow::Borrowed(include_bytes!(concat!(env!("OUT_DIR"), "/wetlands.png"))),
    ocean: Cow::Borrowed(include_bytes!(concat!(env!("OUT_DIR"), "/ocean.png"))),
};
