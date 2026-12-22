pub fn euclidean_mod(a: isize, b: usize) -> usize {
    let b = b as isize;
    ((a % b) + b) as usize % b as usize
}

pub fn div_floor(a: isize, b: isize) -> isize {
    let mut q = a / b;
    if (a ^ b) < 0 && a % b != 0 {
        q -= 1;
    }
    q
}
#[cfg(test)]
mod tests {
    use super::{div_floor, euclidean_mod};

    #[test]
    fn div_floor_rounds_towards_negative_infinity() {
        assert_eq!(div_floor(7, 4), 1);
        assert_eq!(div_floor(-1, 4), -1);
        assert_eq!(div_floor(-4, 4), -1);
        assert_eq!(div_floor(-5, 4), -2);
        assert_eq!(div_floor(0, 4), 0);
    }

    #[test]
    fn euclidean_mod_is_never_negative() {
        assert_eq!(euclidean_mod(5, 4), 1);
        assert_eq!(euclidean_mod(-1, 4), 3);
        assert_eq!(euclidean_mod(-4, 4), 0);
        assert_eq!(euclidean_mod(0, 4), 0);
    }
}
