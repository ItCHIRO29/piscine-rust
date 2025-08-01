pub mod areas_volumes;
pub use crate::areas_volumes::*;

pub fn area_fit(
    (x, y): (usize, usize),
    kind: areas_volumes::GeometricalShapes,
    times: usize,
    (a, b): (usize, usize),
) -> bool {
    let a2 = rectangle_area(x, y) as usize;
    match kind {
        GeometricalShapes::Rectangle => {
            let a1 = rectangle_area(a, b) as usize;
            return a1 * times <= a2;
        }
        GeometricalShapes::Square => {
            let a1 = square_area(a) as usize;
            return a1 * times <= a2;
        }
        GeometricalShapes::Circle => {
            let a1 = circle_area(a) as usize;
            return a1 * times <= a2;
        }
        GeometricalShapes::Triangle => {
            let a1 = triangle_area(a, b) as usize;
            return a1 * times <= a2;
        }
    }
}

pub fn volume_fit(
    (x, y, z): (usize, usize, usize),
    kind: areas_volumes::GeometricalVolumes,
    times: usize,
    (a, b, c): (usize, usize, usize),
) -> bool {
    // todo!()
    let v2: usize;
    if x != y || y != z || z != a {
        v2 = parallelepiped_volume(x, y, z);
    } else {
        v2 = cube_volume(x);
    }
    //let v2 = rectangle_area(x, y) as usize;
    match kind {
        GeometricalVolumes::Cube => {
            let v1 = cube_volume(a) as usize;
            return v1 * times <= v2;
        }
        GeometricalVolumes::Sphere => {
            let v1 = sphere_volume(a) as usize;
            return v1 * times <= v2;
        }
        GeometricalVolumes::Cone => {
            let v1 = cone_volume(a, b) as usize;
            return v1 * times <= v2;
        }
        GeometricalVolumes::TriangularPyramid => {
            let v1 = triangular_pyramid_volume(a as f64, b) as usize;
            return v1 * times <= v2;
        }
        GeometricalVolumes::Parallelepiped => {
            let v1 = parallelepiped_volume(a, b, c);
            let volume2 = parallelepiped_volume(x, y, z);
            return (v1 as usize * times) <= volume2 as usize;
        }
    }
}
