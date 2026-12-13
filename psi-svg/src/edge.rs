use psi_topology::layout::Boundary;

const _: () = assert!(Boundary::MIN.0 == 1);

pub const fn linear_boundary_position(boundary: Boundary) -> f64 {
    (boundary.0 as f64 - 0.2) / (Boundary::MAX.0 + 1) as f64
}
