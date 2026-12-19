use either::Either;
use euclid::Length;
use psi_topology::layout::Boundary;

use crate::{
    PathDirective, PathDirectiveCubic,
    units::{Directive, RawDirectiveTransform, RawUnitSquarePoint, UnitSquare},
};

const _: () = assert!(Boundary::MIN.0 == 1);

pub const fn linear_boundary_position(boundary: Boundary) -> f64 {
    (boundary.0 as f64 - 0.2) / (Boundary::MAX.0 + 1) as f64
}

pub struct EdgeCurve<'a> {
    directives: [&'a [PathDirective<UnitSquare>]; Boundary::MAX.0 + 1],
    endpoints: [RawUnitSquarePoint; Boundary::MAX.0 + 2],
    highest: Length<f64, UnitSquare>,
}

pub(crate) struct EdgeCurveResolveSegment {
    pub(crate) b0: usize,
    pub(crate) b1: usize,
}

impl<'a> EdgeCurve<'a> {
    pub const fn new(directives: [&'a [PathDirective<UnitSquare>]; Boundary::MAX.0 + 1]) -> Self {
        const fn endpoint(directives: &[PathDirective<UnitSquare>]) -> RawUnitSquarePoint {
            match &directives[directives.len() - 1] {
                PathDirective::Start(_) | PathDirective::End => {
                    panic!("Expected only midpoints in edge curve")
                }
                PathDirective::Linear(p1)
                | PathDirective::Cubic(PathDirectiveCubic { c0: _, c1: _, p1 }) => *p1,
            }
        }

        const fn max(
            a: Length<f64, UnitSquare>,
            b: Length<f64, UnitSquare>,
        ) -> Length<f64, UnitSquare> {
            if a.0 > b.0 { a } else { b }
        }

        let endpoints = [
            RawUnitSquarePoint::new(0.0, 0.0),
            endpoint(directives[0]),
            endpoint(directives[1]),
            endpoint(directives[2]),
            endpoint(directives[3]),
            endpoint(directives[4]),
            endpoint(directives[5]),
            endpoint(directives[6]),
        ];
        let last = &endpoints[endpoints.len() - 1];
        assert!(last.x == 1.0);
        assert!(last.y == 0.0);

        let mut highest = Length::new(0.0);
        let mut i = 0;
        while i < directives.len() {
            let mut j = 0;
            while j < directives[i].len() {
                match &directives[i][j] {
                    PathDirective::Start(_) | PathDirective::End => {
                        panic!("Expected only midpoints in edge curve")
                    }
                    PathDirective::Linear(p1) => {
                        highest = max(highest, Length::new(p1.y));
                    }
                    PathDirective::Cubic(PathDirectiveCubic { c0, c1, p1 }) => {
                        highest = max(highest, Length::new(c0.y));
                        highest = max(highest, Length::new(c1.y));
                        highest = max(highest, Length::new(p1.y));
                    }
                };
                j += 1;
            }
            i += 1;
        }

        Self {
            directives,
            endpoints,
            highest,
        }
    }

    pub(crate) const fn boundary(&self, boundary: Boundary) -> RawUnitSquarePoint {
        self.endpoints[boundary.0]
    }

    pub(crate) fn resolve_segment(
        &self,
        xform: &RawDirectiveTransform,
        EdgeCurveResolveSegment { b0, b1 }: EdgeCurveResolveSegment,
    ) -> impl Iterator<Item = PathDirective<Directive>> {
        if b0 <= b1 {
            Either::Left(
                self.directives[b0..b1]
                    .iter()
                    .flat_map(|curve| curve.iter())
                    .map(move |directive| directive.transform(xform)),
            )
        } else {
            Either::Right({
                let mut endpoint = self.endpoints[b1];
                self.directives[b1..b0]
                    .iter()
                    .flat_map(|curve| curve.iter())
                    .map(move |directive| {
                        match directive {
                            PathDirective::Start(_) | PathDirective::End => {
                                panic!("Expected only midpoints in edge curve")
                            }
                            PathDirective::Linear(p1) => {
                                let p0 = endpoint;
                                endpoint = *p1;
                                PathDirective::Linear(p0)
                            }
                            PathDirective::Cubic(PathDirectiveCubic { c0, c1, p1 }) => {
                                let p0 = endpoint;
                                endpoint = *p1;
                                PathDirective::Cubic(PathDirectiveCubic {
                                    c0: *c1,
                                    c1: *c0,
                                    p1: p0,
                                })
                            }
                        }
                        .transform(xform)
                    })
                    .collect::<Vec<_>>()
                    .into_iter()
                    .rev()
            })
        }
    }

    pub(crate) const fn highest(&self) -> Length<f64, UnitSquare> {
        self.highest
    }
}
