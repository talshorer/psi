use psi_svg::{
    PathDirective,
    edge::{EdgeCurve, linear_boundary_position},
    units::RawUnitSquarePoint,
};
use psi_topology::layout::Boundary;

const fn point(x: f64) -> RawUnitSquarePoint {
    RawUnitSquarePoint::new(x, 0.0)
}

pub(crate) const EDGE_CURVE_STRAIGHT: EdgeCurve = EdgeCurve::new([
    &[PathDirective::Linear(point(linear_boundary_position(
        Boundary(1),
    )))],
    &[PathDirective::Linear(point(linear_boundary_position(
        Boundary(2),
    )))],
    &[PathDirective::Linear(point(linear_boundary_position(
        Boundary(3),
    )))],
    &[PathDirective::Linear(point(linear_boundary_position(
        Boundary(4),
    )))],
    &[PathDirective::Linear(point(linear_boundary_position(
        Boundary(5),
    )))],
    &[PathDirective::Linear(point(linear_boundary_position(
        Boundary(6),
    )))],
    &[PathDirective::Linear(point(1.0))],
]);

mod generated {
    include!(concat!(env!("OUT_DIR"), "/edge_curve.rs"));
}

pub(crate) use generated::EDGE_CURVE_CUBIC;
