use glam;
use std::cmp;

pub type DVec2 = glam::DVec2;
pub type IVec2 = glam::I64Vec2;
pub type Point = DVec2;

pub type DVec3 = glam::DVec3;
pub type IVec3 = glam::I64Vec3;
pub type Point3D = DVec3;

pub trait VectorUtilities2D {
    type VectorType;
    type Scalar;

    /// Returns the origin (0, 0)
    fn origin() -> Self::VectorType;

    fn in_area(start: &Self::VectorType, end: &Self::VectorType, p: &Self::VectorType) -> bool;

    fn polygon_area(polygon: &Vec<Self::VectorType>) -> Self::Scalar;

    /// Returns all 4 (NESW) Vec2s around this Vec2
    fn adjacent_cardinal(&self) -> [Self::VectorType; 4];

    /// Returns all 8 Vec2s around this Vec2
    fn adjacent(&self) -> [Self::VectorType; 8];

    fn manhattan_distance(&self, other: &Self::VectorType) -> Self::Scalar;

    fn cartesian_product(&self, other: &Self::VectorType) -> Vec<Self::VectorType>;
}

pub trait VectorUtilities3D {
    type VectorType;
    type Scalar;

    /// Returns the origin (0, 0, 0)
    fn origin() -> Self::VectorType;

    fn in_volume(start: &Self::VectorType, end: &Self::VectorType, p: &Self::VectorType) -> bool;

    /// Returns all 6 (NESWUD) Vec3s around this Vec3
    fn adjacent_cardinal(&self) -> [Self::VectorType; 6];

    /// Returns all 26 Vec3s around this Vec3
    fn adjacent(&self) -> [Self::VectorType; 26];

    fn manhattan_distance(&self, other: &Self::VectorType) -> Self::Scalar;

    fn cartesian_product(&self, other: &Self::VectorType) -> Vec<Self::VectorType>;
}

impl VectorUtilities2D for DVec2 {
    type VectorType = Self;
    type Scalar = f64;

    fn origin() -> Self::VectorType {
        Self::ZERO
    }

    fn in_area(start: &Self::VectorType, end: &Self::VectorType, p: &Self::VectorType) -> bool {
        p.x >= start.x && p.x <= end.x && p.y >= start.y && p.y <= end.y
    }

    fn polygon_area(polygon: &Vec<Self::VectorType>) -> Self::Scalar {
        let mut area = 0.0;
        for i in 0..polygon.len() {
            let current = &polygon[i];
            let next = &polygon[(i + 1) % polygon.len()];
            area += (current.x * next.y) - (current.y * next.x);
        }

        area.abs() / 2.0
    }

    fn adjacent_cardinal(&self) -> [Self::VectorType; 4] {
        [
            Self::new(self.x + 1.0, self.y),
            Self::new(self.x - 1.0, self.y),
            Self::new(self.x, self.y + 1.0),
            Self::new(self.x, self.y - 1.0),
        ]
    }

    fn adjacent(&self) -> [Self::VectorType; 8] {
        [
            Self::new(self.x + 1.0, self.y),
            Self::new(self.x - 1.0, self.y),
            Self::new(self.x, self.y + 1.0),
            Self::new(self.x, self.y - 1.0),
            Self::new(self.x + 1.0, self.y + 1.0),
            Self::new(self.x - 1.0, self.y - 1.0),
            Self::new(self.x + 1.0, self.y - 1.0),
            Self::new(self.x - 1.0, self.y + 1.0),
        ]
    }

    fn manhattan_distance(&self, other: &Self::VectorType) -> Self::Scalar {
        (other.x - self.x).abs() + (other.y - self.y).abs()
    }

    fn cartesian_product(&self, other: &Self::VectorType) -> Vec<Self::VectorType> {
        let min_x = if self.x <= other.x { self.x } else { other.x };
        let max_x = if self.x > other.x { self.x } else { other.x };
        let min_y = if self.y <= other.y { self.y } else { other.y };
        let max_y = if self.y > other.y { self.y } else { other.y };

        let mut res = Vec::new();
        let mut x = min_x;
        while x <= max_x {
            let mut y = min_y;
            while y <= max_y {
                res.push(Self::new(x, y));
                y += 1.0;
            }
            x += 1.0;
        }

        res
    }
}

impl VectorUtilities2D for IVec2 {
    type VectorType = Self;
    type Scalar = i64;

    fn origin() -> Self::VectorType {
        Self::ZERO
    }

    fn in_area(start: &Self::VectorType, end: &Self::VectorType, p: &Self::VectorType) -> bool {
        p.x >= start.x && p.x <= end.x && p.y >= start.y && p.y <= end.y
    }

    fn polygon_area(polygon: &Vec<Self::VectorType>) -> Self::Scalar {
        let mut area = 0;
        for i in 0..polygon.len() {
            let current = &polygon[i];
            let next = &polygon[(i + 1) % polygon.len()];
            area += (current.x * next.y) - (current.y * next.x);
        }

        area.abs() / 2
    }

    fn adjacent_cardinal(&self) -> [Self::VectorType; 4] {
        [
            Self::new(self.x + 1, self.y),
            Self::new(self.x - 1, self.y),
            Self::new(self.x, self.y + 1),
            Self::new(self.x, self.y - 1),
        ]
    }

    fn adjacent(&self) -> [Self::VectorType; 8] {
        [
            Self::new(self.x + 1, self.y),
            Self::new(self.x - 1, self.y),
            Self::new(self.x, self.y + 1),
            Self::new(self.x, self.y - 1),
            Self::new(self.x + 1, self.y + 1),
            Self::new(self.x - 1, self.y - 1),
            Self::new(self.x + 1, self.y - 1),
            Self::new(self.x - 1, self.y + 1),
        ]
    }

    fn manhattan_distance(&self, other: &Self::VectorType) -> Self::Scalar {
        (other.x - self.x).abs() + (other.y - self.y).abs()
    }

    fn cartesian_product(&self, other: &Self::VectorType) -> Vec<Self::VectorType> {
        let min_x = cmp::min(self.x, other.x);
        let max_x = cmp::max(self.x, other.x);
        let min_y = cmp::min(self.y, other.y);
        let max_y = cmp::max(self.y, other.y);

        let mut res = Vec::new();
        for x in min_x..=max_x {
            for y in min_y..=max_y {
                res.push(Self::new(x, y));
            }
        }

        res
    }
}

impl VectorUtilities3D for DVec3 {
    type VectorType = Self;
    type Scalar = f64;

    fn origin() -> Self::VectorType {
        Self::ZERO
    }

    fn in_volume(start: &Self::VectorType, end: &Self::VectorType, p: &Self::VectorType) -> bool {
        p.x >= start.x
            && p.x <= end.x
            && p.y >= start.y
            && p.y <= end.y
            && p.z >= start.z
            && p.z <= end.z
    }

    fn adjacent_cardinal(&self) -> [Self::VectorType; 6] {
        [
            Self::new(self.x + 1.0, self.y, self.z),
            Self::new(self.x - 1.0, self.y, self.z),
            Self::new(self.x, self.y + 1.0, self.z),
            Self::new(self.x, self.y - 1.0, self.z),
            Self::new(self.x, self.y, self.z + 1.0),
            Self::new(self.x, self.y, self.z - 1.0),
        ]
    }

    fn adjacent(&self) -> [Self::VectorType; 26] {
        [
            Self::new(self.x + 1.0, self.y, self.z),
            Self::new(self.x - 1.0, self.y, self.z),
            Self::new(self.x, self.y + 1.0, self.z),
            Self::new(self.x, self.y - 1.0, self.z),
            Self::new(self.x + 1.0, self.y + 1.0, self.z),
            Self::new(self.x - 1.0, self.y - 1.0, self.z),
            Self::new(self.x + 1.0, self.y - 1.0, self.z),
            Self::new(self.x - 1.0, self.y + 1.0, self.z),
            Self::new(self.x, self.y, self.z + 1.0),
            Self::new(self.x + 1.0, self.y, self.z + 1.0),
            Self::new(self.x - 1.0, self.y, self.z + 1.0),
            Self::new(self.x, self.y + 1.0, self.z + 1.0),
            Self::new(self.x, self.y - 1.0, self.z + 1.0),
            Self::new(self.x + 1.0, self.y + 1.0, self.z + 1.0),
            Self::new(self.x - 1.0, self.y - 1.0, self.z + 1.0),
            Self::new(self.x + 1.0, self.y - 1.0, self.z + 1.0),
            Self::new(self.x - 1.0, self.y + 1.0, self.z + 1.0),
            Self::new(self.x, self.y, self.z - 1.0),
            Self::new(self.x + 1.0, self.y, self.z - 1.0),
            Self::new(self.x - 1.0, self.y, self.z - 1.0),
            Self::new(self.x, self.y + 1.0, self.z - 1.0),
            Self::new(self.x, self.y - 1.0, self.z - 1.0),
            Self::new(self.x + 1.0, self.y + 1.0, self.z - 1.0),
            Self::new(self.x - 1.0, self.y - 1.0, self.z - 1.0),
            Self::new(self.x + 1.0, self.y - 1.0, self.z - 1.0),
            Self::new(self.x - 1.0, self.y + 1.0, self.z - 1.0),
        ]
    }

    fn manhattan_distance(&self, other: &Self::VectorType) -> Self::Scalar {
        (other.x - self.x).abs() + (other.y - self.y).abs() + (other.z - self.z).abs()
    }

    fn cartesian_product(&self, other: &Self::VectorType) -> Vec<Self::VectorType> {
        let min_x = if self.x <= other.x { self.x } else { other.x };
        let max_x = if self.x > other.x { self.x } else { other.x };
        let min_y = if self.y <= other.y { self.y } else { other.y };
        let max_y = if self.y > other.y { self.y } else { other.y };
        let min_z = if self.z <= other.z { self.z } else { other.z };
        let max_z = if self.z > other.z { self.z } else { other.z };

        let mut res = Vec::new();
        let mut x = min_x;
        while x <= max_x {
            let mut y = min_y;
            while y <= max_y {
                let mut z = min_z;
                while z <= max_z {
                    res.push(Self::new(x, y, z));
                    z += 1.0;
                }
                y += 1.0;
            }
            x += 1.0;
        }

        res
    }
}

impl VectorUtilities3D for IVec3 {
    type VectorType = Self;
    type Scalar = i64;

    fn origin() -> Self::VectorType {
        Self::ZERO
    }

    fn in_volume(start: &Self::VectorType, end: &Self::VectorType, p: &Self::VectorType) -> bool {
        p.x >= start.x
            && p.x <= end.x
            && p.y >= start.y
            && p.y <= end.y
            && p.z >= start.z
            && p.z <= end.z
    }

    fn adjacent_cardinal(&self) -> [Self::VectorType; 6] {
        [
            Self::new(self.x + 1, self.y, self.z),
            Self::new(self.x - 1, self.y, self.z),
            Self::new(self.x, self.y + 1, self.z),
            Self::new(self.x, self.y - 1, self.z),
            Self::new(self.x, self.y, self.z + 1),
            Self::new(self.x, self.y, self.z - 1),
        ]
    }

    fn adjacent(&self) -> [Self::VectorType; 26] {
        [
            Self::new(self.x + 1, self.y, self.z),
            Self::new(self.x - 1, self.y, self.z),
            Self::new(self.x, self.y + 1, self.z),
            Self::new(self.x, self.y - 1, self.z),
            Self::new(self.x + 1, self.y + 1, self.z),
            Self::new(self.x - 1, self.y - 1, self.z),
            Self::new(self.x + 1, self.y - 1, self.z),
            Self::new(self.x - 1, self.y + 1, self.z),
            Self::new(self.x, self.y, self.z + 1),
            Self::new(self.x + 1, self.y, self.z + 1),
            Self::new(self.x - 1, self.y, self.z + 1),
            Self::new(self.x, self.y + 1, self.z + 1),
            Self::new(self.x, self.y - 1, self.z + 1),
            Self::new(self.x + 1, self.y + 1, self.z + 1),
            Self::new(self.x - 1, self.y - 1, self.z + 1),
            Self::new(self.x + 1, self.y - 1, self.z + 1),
            Self::new(self.x - 1, self.y + 1, self.z + 1),
            Self::new(self.x, self.y, self.z - 1),
            Self::new(self.x + 1, self.y, self.z - 1),
            Self::new(self.x - 1, self.y, self.z - 1),
            Self::new(self.x, self.y + 1, self.z - 1),
            Self::new(self.x, self.y - 1, self.z - 1),
            Self::new(self.x + 1, self.y + 1, self.z - 1),
            Self::new(self.x - 1, self.y - 1, self.z - 1),
            Self::new(self.x + 1, self.y - 1, self.z - 1),
            Self::new(self.x - 1, self.y + 1, self.z - 1),
        ]
    }

    fn manhattan_distance(&self, other: &Self::VectorType) -> Self::Scalar {
        (other.x - self.x).abs() + (other.y - self.y).abs() + (other.z - self.z).abs()
    }

    fn cartesian_product(&self, other: &Self::VectorType) -> Vec<Self::VectorType> {
        let min_x = cmp::min(self.x, other.x);
        let max_x = cmp::max(self.x, other.x);
        let min_y = cmp::min(self.y, other.y);
        let max_y = cmp::max(self.y, other.y);
        let min_z = cmp::min(self.z, other.z);
        let max_z = cmp::max(self.z, other.z);

        let mut res = Vec::new();
        for x in min_x..=max_x {
            for y in min_y..=max_y {
                for z in min_z..=max_z {
                    res.push(Self::new(x, y, z));
                }
            }
        }

        res
    }
}
