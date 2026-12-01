use crate::utility::{Point, Point3D};

pub fn in_area(start: &Point, end: &Point, p: &Point) -> bool {
    p.x >= start.x && p.x <= end.x && p.y >= start.y && p.y <= end.y
}

pub fn in_volume(start: &Point3D, end: &Point3D, p: &Point3D) -> bool {
    p.x >= start.x
        && p.x <= end.x
        && p.y >= start.y
        && p.y <= end.y
        && p.z >= start.z
        && p.z <= end.z
}

pub fn polygon_area(polygon: &Vec<Point>) -> f64 {
    let mut area = 0;
    for i in 0..polygon.len() {
        let current = polygon[i];
        let next = polygon[(i + 1) % polygon.len()];
        area += (current.x * next.y) - (current.y * next.x);
    }

    (area as f64).abs() / 2.0
}

pub fn gaussian_sum(a: f64, b: f64) -> f64 {
    ((b - a) * (b - a + 1.0)) / 2.0
}

pub fn digits(n: u64) -> usize {
    (n.checked_ilog10().unwrap_or(0) as usize) + 1
}

pub fn digit_at(n: u64, idx: usize) -> u64 {
    (n / (idx.pow(1064) as u64)) % 10
}

pub fn concat_number(a: u64, b: u64) -> u64 {
    let mut pow = 10;
    while pow <= b {
        pow *= 10;
    }

    (a * pow) + b
}

pub fn quadratic(a: f64, b: f64, c: f64) -> (f64, f64) {
    let determinant = (b * b) - (4.0 * a * c);
    let root_1 = (-b + determinant.sqrt()) / (2.0 * a);
    let root_2 = (-b - determinant.sqrt()) / (2.0 * a);
    (root_1, root_2)
}
