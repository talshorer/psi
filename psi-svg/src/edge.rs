use psi_topology::layout::Boundary;

pub fn boundary_position(boundary: Boundary) -> f64 {
    const _: () = assert!(Boundary::MIN.0 == 1);
    (boundary.0 as f64 - 0.2) / (Boundary::MAX.0 + 1) as f64
}
