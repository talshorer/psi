use euclid::Point2D;

#[derive(Clone)]
pub struct UnitSquare;
pub struct Pixel;
pub(crate) struct Directive;

pub type RawUnitSquarePoint = Point2D<f64, UnitSquare>;
pub(crate) type DirectivePoint = Point2D<f64, Directive>;
