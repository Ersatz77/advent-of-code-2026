use std::ops::{Add, AddAssign, Div, DivAssign, Mul, MulAssign, Neg, Sub, SubAssign};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Point {
    pub x: i64,
    pub y: i64,
}

impl Point {
    pub const ORIGIN: Self = Self::new(0, 0);

    #[inline]
    pub const fn new(x: i64, y: i64) -> Self {
        Self { x, y }
    }

    #[inline]
    pub fn manhattan(&self, rhs: &Self) -> i64 {
        (self.x - rhs.x).abs() + (self.y - rhs.y).abs()
    }

    #[inline]
    pub fn dot(&self, rhs: &Self) -> i64 {
        self.x * rhs.x + self.y * rhs.y
    }

    #[inline]
    pub fn adjacent_cardinal(&self) -> [Self; 4] {
        [
            Self::new(self.x + 1, self.y),
            Self::new(self.x - 1, self.y),
            Self::new(self.x, self.y + 1),
            Self::new(self.x, self.y - 1),
        ]
    }

    #[inline]
    pub fn adjacent(&self) -> [Self; 8] {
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

    #[inline]
    pub fn cartesian_product(&self, rhs: &Self) -> Vec<Self> {
        let min_x = self.x.min(rhs.x);
        let max_x = self.x.max(rhs.x);
        let min_y = self.y.min(rhs.y);
        let max_y = self.y.max(rhs.y);

        let mut res = Vec::new();
        for x in min_x..=max_x {
            for y in min_y..=max_y {
                res.push(Self::new(x, y));
            }
        }

        res
    }
}

impl From<[i64; 2]> for Point {
    #[inline]
    fn from(value: [i64; 2]) -> Self {
        Self::new(value[0], value[1])
    }
}

impl From<(i64, i64)> for Point {
    #[inline]
    fn from(value: (i64, i64)) -> Self {
        Self::new(value.0, value.1)
    }
}

impl Neg for Point {
    type Output = Self;

    #[inline]
    fn neg(self) -> Self::Output {
        Self::new(-self.x, -self.y)
    }
}

impl Add for Point {
    type Output = Self;

    #[inline]
    fn add(self, rhs: Self) -> Self::Output {
        Self::new(self.x + rhs.x, self.y + rhs.y)
    }
}

impl Sub for Point {
    type Output = Self;

    #[inline]
    fn sub(self, rhs: Self) -> Self::Output {
        Self::new(self.x - rhs.x, self.y - rhs.y)
    }
}

impl Mul for Point {
    type Output = Self;

    #[inline]
    fn mul(self, rhs: Self) -> Self::Output {
        Self::new(self.x * rhs.x, self.y * rhs.y)
    }
}

impl Div for Point {
    type Output = Self;

    #[inline]
    fn div(self, rhs: Self) -> Self::Output {
        Self::new(self.x / rhs.x, self.y / rhs.y)
    }
}

impl AddAssign for Point {
    #[inline]
    fn add_assign(&mut self, rhs: Self) {
        self.x += rhs.x;
        self.y += rhs.y;
    }
}

impl SubAssign for Point {
    #[inline]
    fn sub_assign(&mut self, rhs: Self) {
        self.x -= rhs.x;
        self.y -= rhs.y;
    }
}

impl MulAssign for Point {
    #[inline]
    fn mul_assign(&mut self, rhs: Self) {
        self.x *= rhs.x;
        self.y *= rhs.y;
    }
}

impl DivAssign for Point {
    #[inline]
    fn div_assign(&mut self, rhs: Self) {
        self.x /= rhs.x;
        self.y /= rhs.y;
    }
}

impl Add<i64> for Point {
    type Output = Self;

    #[inline]
    fn add(self, rhs: i64) -> Self::Output {
        Self::new(self.x + rhs, self.y + rhs)
    }
}

impl Sub<i64> for Point {
    type Output = Self;

    #[inline]
    fn sub(self, rhs: i64) -> Self::Output {
        Self::new(self.x - rhs, self.y - rhs)
    }
}

impl Mul<i64> for Point {
    type Output = Self;

    #[inline]
    fn mul(self, rhs: i64) -> Self::Output {
        Self::new(self.x * rhs, self.y * rhs)
    }
}

impl Div<i64> for Point {
    type Output = Self;

    #[inline]
    fn div(self, rhs: i64) -> Self::Output {
        Self::new(self.x / rhs, self.y / rhs)
    }
}

impl AddAssign<i64> for Point {
    #[inline]
    fn add_assign(&mut self, rhs: i64) {
        self.x += rhs;
        self.y += rhs;
    }
}

impl SubAssign<i64> for Point {
    #[inline]
    fn sub_assign(&mut self, rhs: i64) {
        self.x -= rhs;
        self.y -= rhs;
    }
}

impl MulAssign<i64> for Point {
    #[inline]
    fn mul_assign(&mut self, rhs: i64) {
        self.x *= rhs;
        self.y *= rhs;
    }
}

impl DivAssign<i64> for Point {
    #[inline]
    fn div_assign(&mut self, rhs: i64) {
        self.x /= rhs;
        self.y /= rhs;
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Point3D {
    pub x: i64,
    pub y: i64,
    pub z: i64,
}

impl Point3D {
    pub const ORIGIN: Self = Self::new(0, 0, 0);

    #[inline]
    pub const fn new(x: i64, y: i64, z: i64) -> Self {
        Self { x, y, z }
    }

    #[inline]
    pub fn manhattan(&self, rhs: &Self) -> i64 {
        (self.x - rhs.x).abs() + (self.y - rhs.y).abs() + (self.z - rhs.z).abs()
    }

    #[inline]
    pub fn dot(&self, rhs: &Self) -> i64 {
        self.x * rhs.x + self.y * rhs.y + self.z * rhs.z
    }

    #[inline]
    fn adjacent_cardinal(&self) -> [Self; 6] {
        [
            Self::new(self.x + 1, self.y, self.z),
            Self::new(self.x - 1, self.y, self.z),
            Self::new(self.x, self.y + 1, self.z),
            Self::new(self.x, self.y - 1, self.z),
            Self::new(self.x, self.y, self.z + 1),
            Self::new(self.x, self.y, self.z - 1),
        ]
    }

    #[inline]
    fn adjacent(&self) -> [Self; 26] {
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

    #[inline]
    pub fn cartesian_product(&self, rhs: &Self) -> Vec<Self> {
        let min_x = self.x.min(rhs.x);
        let max_x = self.x.max(rhs.x);
        let min_y = self.y.min(rhs.y);
        let max_y = self.y.max(rhs.y);
        let min_z = self.z.min(rhs.z);
        let max_z = self.z.max(rhs.z);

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

impl From<[i64; 3]> for Point3D {
    #[inline]
    fn from(value: [i64; 3]) -> Self {
        Self::new(value[0], value[1], value[2])
    }
}

impl From<(i64, i64, i64)> for Point3D {
    #[inline]
    fn from(value: (i64, i64, i64)) -> Self {
        Self::new(value.0, value.1, value.2)
    }
}

impl Neg for Point3D {
    type Output = Self;

    #[inline]
    fn neg(self) -> Self::Output {
        Self::new(-self.x, -self.y, -self.z)
    }
}

impl Add for Point3D {
    type Output = Self;

    #[inline]
    fn add(self, rhs: Self) -> Self::Output {
        Self::new(self.x + rhs.x, self.y + rhs.y, self.z + rhs.z)
    }
}

impl Sub for Point3D {
    type Output = Self;

    #[inline]
    fn sub(self, rhs: Self) -> Self::Output {
        Self::new(self.x - rhs.x, self.y - rhs.y, self.z - rhs.z)
    }
}

impl Mul for Point3D {
    type Output = Self;

    #[inline]
    fn mul(self, rhs: Self) -> Self::Output {
        Self::new(self.x * rhs.x, self.y * rhs.y, self.z * rhs.z)
    }
}

impl Div for Point3D {
    type Output = Self;

    #[inline]
    fn div(self, rhs: Self) -> Self::Output {
        Self::new(self.x / rhs.x, self.y / rhs.y, self.z / rhs.z)
    }
}

impl AddAssign for Point3D {
    #[inline]
    fn add_assign(&mut self, rhs: Self) {
        self.x += rhs.x;
        self.y += rhs.y;
        self.z += rhs.z;
    }
}

impl SubAssign for Point3D {
    #[inline]
    fn sub_assign(&mut self, rhs: Self) {
        self.x -= rhs.x;
        self.y -= rhs.y;
        self.z -= rhs.z;
    }
}

impl MulAssign for Point3D {
    #[inline]
    fn mul_assign(&mut self, rhs: Self) {
        self.x *= rhs.x;
        self.y *= rhs.y;
        self.z *= rhs.z;
    }
}

impl DivAssign for Point3D {
    #[inline]
    fn div_assign(&mut self, rhs: Self) {
        self.x /= rhs.x;
        self.y /= rhs.y;
        self.z /= rhs.z;
    }
}

impl Add<i64> for Point3D {
    type Output = Self;

    #[inline]
    fn add(self, rhs: i64) -> Self::Output {
        Self::new(self.x + rhs, self.y + rhs, self.z + rhs)
    }
}

impl Sub<i64> for Point3D {
    type Output = Self;

    #[inline]
    fn sub(self, rhs: i64) -> Self::Output {
        Self::new(self.x - rhs, self.y - rhs, self.z - rhs)
    }
}

impl Mul<i64> for Point3D {
    type Output = Self;

    #[inline]
    fn mul(self, rhs: i64) -> Self::Output {
        Self::new(self.x * rhs, self.y * rhs, self.z * rhs)
    }
}

impl Div<i64> for Point3D {
    type Output = Self;

    #[inline]
    fn div(self, rhs: i64) -> Self::Output {
        Self::new(self.x / rhs, self.y / rhs, self.z / rhs)
    }
}

impl AddAssign<i64> for Point3D {
    #[inline]
    fn add_assign(&mut self, rhs: i64) {
        self.x += rhs;
        self.y += rhs;
        self.z += rhs;
    }
}

impl SubAssign<i64> for Point3D {
    #[inline]
    fn sub_assign(&mut self, rhs: i64) {
        self.x -= rhs;
        self.y -= rhs;
        self.z -= rhs;
    }
}

impl MulAssign<i64> for Point3D {
    #[inline]
    fn mul_assign(&mut self, rhs: i64) {
        self.x *= rhs;
        self.y *= rhs;
        self.z *= rhs;
    }
}

impl DivAssign<i64> for Point3D {
    #[inline]
    fn div_assign(&mut self, rhs: i64) {
        self.x /= rhs;
        self.y /= rhs;
        self.z /= rhs;
    }
}
