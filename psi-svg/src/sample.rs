use euclid::Point2D;

use crate::PathDirectiveCubic;

pub struct SingleCubicCurveLerp<U> {
    pub q0: Point2D<f64, U>,
    pub q2: Point2D<f64, U>,
    pub r0: Point2D<f64, U>,
    pub r1: Point2D<f64, U>,
    pub m: Point2D<f64, U>,
}

pub struct SingleCubicCurve<U> {
    pub p0: Point2D<f64, U>,
    pub directive: PathDirectiveCubic<U>,
}

impl<U> SingleCubicCurve<U> {
    fn lerp(&self, t: f64) -> SingleCubicCurveLerp<U> {
        debug_assert_eq!(t.clamp(0.0, 1.0), t);
        // https://en.wikipedia.org/wiki/B%C3%A9zier_curve#Higher-order_curves
        let q0 = self.p0.lerp(self.directive.c0, t);
        let q1 = self.directive.c0.lerp(self.directive.c1, t);
        let q2 = self.directive.c1.lerp(self.directive.p1, t);
        let r0 = q0.lerp(q1, t);
        let r1 = q1.lerp(q2, t);
        let m = r0.lerp(r1, t);
        SingleCubicCurveLerp { q0, q2, r0, r1, m }
    }
}

struct SingleCubicCurveSample {
    t: f64,
    length_up_to: f64,
}

pub struct SingleCubicCurveSamples<U> {
    curve: SingleCubicCurve<U>,
    total_length: f64,
    samples: Vec<SingleCubicCurveSample>,
}

impl<U> SingleCubicCurveSamples<U> {
    const STEPS: usize = 1000;

    pub fn new(curve: SingleCubicCurve<U>) -> Self {
        let mut samples = Vec::new();
        let mut total_length = 0.0;
        let mut cursor = curve.p0;
        for step in 0..Self::STEPS {
            let t = step as f64 / Self::STEPS as f64;
            let new = curve.lerp(t).m;
            total_length += new.distance_to(cursor);
            cursor = new;
            samples.push(SingleCubicCurveSample {
                t,
                length_up_to: total_length,
            });
        }
        Self {
            curve,
            total_length,
            samples,
        }
    }

    pub fn curve_to_lerp(&self, length_along: f64) -> SingleCubicCurveLerp<U> {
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

    pub const fn curve(&self) -> &SingleCubicCurve<U> {
        &self.curve
    }

    pub const fn total_length(&self) -> f64 {
        self.total_length
    }
}
