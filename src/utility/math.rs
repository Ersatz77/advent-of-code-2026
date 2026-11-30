use num_traits::{Num, NumCast};

pub fn gaussian_sum<T: Num + NumCast + Copy>(a: T, b: T) -> T {
    let one = T::from(1).unwrap();
    let two = T::from(2).unwrap();
    ((b - a) * (b - a + one)) / two
}

pub fn digits(n: u64) -> usize {
    n.checked_ilog10().unwrap_or(0) as usize + 1
}

pub fn digit_at(n: u64, idx: usize) -> u64 {
    (n / idx.pow(10) as u64) % 10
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
