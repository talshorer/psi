use psi_svg::{
    EmitSvgError, PixelTransform, UnitSquarePoint,
    poly::{Poly, PolyBuilder},
    units::RawUnitSquarePoint,
};
use psi_topology::layout::{Corner, LandNum, Layout, Terrain};

mod edge;
mod for_seg_vor;
mod force_only;
mod texture;

pub use texture::PsiRenderTextureConfig;

fn ocean(xform: &PixelTransform) -> Poly {
    let mut poly = PolyBuilder::default();
    poly.push(UnitSquarePoint::Corner(Corner::Clock1));
    poly.push(UnitSquarePoint::Corner(Corner::Clock11));
    poly.push(UnitSquarePoint::Raw(
        RawUnitSquarePoint::new(-xform.cos(), 1.0) / (2.0 * xform.sin()),
    ));
    poly.poly()
}

#[derive(Debug, thiserror::Error)]
pub enum PsiRenderError {
    #[error("ForSegVor({0})")]
    ForSegVor(#[from] for_seg_vor::ForSegVorError),
    #[error("ForceOnly({0})")]
    ForceOnly(#[from] force_only::ForceOnlyError),
    #[error("EmitSvg({0})")]
    EmitSvg(#[from] EmitSvgError),
}

pub enum PsiRenderAlgo {
    ForSegVor,
    ForceOnly(force_only::ForceOnlyConfig),
}

impl Default for PsiRenderAlgo {
    fn default() -> Self {
        Self::ForceOnly(Default::default())
    }
}

pub fn from_layout(
    layout: &Layout,
    scale: f64,
    theta: f64,
    algo: &PsiRenderAlgo,
    textures: PsiRenderTextureConfig<'_>,
    linear: bool,
) -> Result<String, PsiRenderError> {
    let edge_curve = if linear {
        &edge::EDGE_CURVE_STRAIGHT
    } else {
        &edge::EDGE_CURVE_CUBIC
    };
    let xform = PixelTransform::new(theta, scale, edge_curve);
    let mut poly_lands = match algo {
        PsiRenderAlgo::ForSegVor => for_seg_vor::for_seg_vor(layout)?,
        PsiRenderAlgo::ForceOnly(config) => force_only::force_only(layout, config)?,
    };
    poly_lands
        .0
        .insert(LandNum(0), (Terrain::Ocean, ocean(&xform)));
    let mut out = String::new();
    psi_svg::emit(&mut out, poly_lands, &xform, &textures.blobs())?;
    Ok(out)
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use euclid::Scale;

    use super::*;

    fn force_only() -> PsiRenderAlgo {
        let default = force_only::ForceOnlyConfig::default();
        PsiRenderAlgo::ForceOnly(force_only::ForceOnlyConfig {
            spring_force: default.spring_force * Scale::new(10.0),
            pressure: default.pressure * Scale::new(10.0),
            margin: default.margin,
            spring_force2: default.spring_force2 * Scale::new(10.0),
            edge_push_force: default.edge_push_force * Scale::new(10.0),
            spring_iters: default.spring_iters / 10,
            deflate_iters: default.deflate_iters / 10,
        })
    }

    #[rstest::rstest]
    fn consistent_output(#[values(PsiRenderAlgo::ForSegVor, force_only())] algo: PsiRenderAlgo) {
        const SCALE: f64 = 1000.0;
        const THETA: f64 = std::f64::consts::FRAC_PI_2;
        let mut outputs = HashSet::new();
        for layout in [
            psi_topology::layout::data::A.layout(),
            psi_topology::layout::data::B.layout(),
            psi_topology::layout::data::C.layout(),
            psi_topology::layout::data::D.layout(),
            psi_topology::layout::data::E.layout(),
            psi_topology::layout::data::F.layout(),
            psi_topology::layout::data::G.layout(),
            psi_topology::layout::data::H.layout(),
        ] {
            let factory = || {
                from_layout(
                    &layout,
                    SCALE,
                    THETA,
                    &algo,
                    PsiRenderTextureConfig::default(),
                    true,
                )
                .unwrap()
            };
            let svg = factory();
            assert!(outputs.insert(svg.clone()));
            for _ in 0..2 {
                let svg2 = factory();
                assert_eq!(svg, svg2);
            }
        }
    }
}
