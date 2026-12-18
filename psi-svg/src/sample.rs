use euclid::Point2D;

use crate::{PathDirectiveCubic, RawSegment};

pub struct CubicCurveLerp<U> {
    pub q0: Point2D<f64, U>,
    pub q2: Point2D<f64, U>,
    pub r0: Point2D<f64, U>,
    pub r1: Point2D<f64, U>,
    pub m: Point2D<f64, U>,
}

pub struct CubicCurve<U> {
    pub p0: Point2D<f64, U>,
    pub directive: PathDirectiveCubic<U>,
}

impl<U> CubicCurve<U> {
    fn lerp(&self, t: f64) -> CubicCurveLerp<U> {
        debug_assert_eq!(t.clamp(0.0, 1.0), t);
        // https://en.wikipedia.org/wiki/B%C3%A9zier_curve#Higher-order_curves
        let q0 = self.p0.lerp(self.directive.c0, t);
        let q1 = self.directive.c0.lerp(self.directive.c1, t);
        let q2 = self.directive.c1.lerp(self.directive.p1, t);
        let r0 = q0.lerp(q1, t);
        let r1 = q1.lerp(q2, t);
        let m = r0.lerp(r1, t);
        CubicCurveLerp { q0, q2, r0, r1, m }
    }
}

struct CubicCurveSample<U> {
    t: f64,
    length_up_to: f64,
    point: Point2D<f64, U>,
}

pub struct CubicCurveSamples<U> {
    curve: CubicCurve<U>,
    total_length: f64,
    samples: Vec<CubicCurveSample<U>>,
}

impl<U> CubicCurveSamples<U> {
    const STEPS: usize = 1000;

    pub fn new(curve: CubicCurve<U>) -> Self {
        let mut samples = Vec::new();
        let mut total_length = 0.0;
        let mut cursor = curve.p0;
        for step in 0..Self::STEPS {
            let t = step as f64 / Self::STEPS as f64;
            let new = curve.lerp(t).m;
            total_length += new.distance_to(cursor);
            cursor = new;
            samples.push(CubicCurveSample {
                t,
                length_up_to: total_length,
                point: new,
            });
        }
        Self {
            curve,
            total_length,
            samples,
        }
    }

    pub fn curve_to_lerp(&self, length_along: f64) -> CubicCurveLerp<U> {
        let idx = match self
            .samples
            .binary_search_by(|sample| sample.length_up_to.total_cmp(&length_along))
        {
            Ok(idx) => idx,
            Err(idx) => idx - 1,
        };
        let sample = &self.samples[idx];
        debug_assert!(length_along >= sample.length_up_to);
        debug_assert!(
            self.samples
                .get(idx + 1)
                .is_none_or(|next_sample| length_along < next_sample.length_up_to)
        );
        self.curve.lerp(sample.t)
    }

    pub const fn curve(&self) -> &CubicCurve<U> {
        &self.curve
    }

    pub const fn total_length(&self) -> f64 {
        self.total_length
    }

    pub(crate) fn intersects(&self, segment: &RawSegment<U>) -> Option<Point2D<f64, U>> {
        let mut cursor = self.curve().p0;
        self.samples.iter().find_map(|sample| {
            let crosses = segment.crosses(&RawSegment(cursor, sample.point));
            cursor = sample.point;
            crosses
        })
    }
}
