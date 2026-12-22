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

pub fn plot_line(mut x0: isize, mut y0: isize, x1: isize, y1: isize) -> Vec<(isize, isize)> {
    let mut points = Vec::new();
    let dx = (x1 - x0).abs();
    let sx = if x0 < x1 { 1 } else { -1 };
    let dy = -((y1 - y0).abs());
    let sy = if y0 < y1 { 1 } else { -1 };
    let mut error = dx + dy;

    loop {
        points.push((x0, y0));
        let e2 = 2 * error;
        if e2 >= dy {
            if x0 == x1 { break; }
            error += dy;
            x0 += sx;
        }
        if e2 <= dx {
            if y0 == y1 { break; }
            error += dx;
            y0 += sy;
        }
    }

    points
}

#[cfg(test)]
mod tests {
    use super::{div_floor, euclidean_mod, plot_line};

    #[test]
    fn single_point_line_is_that_point() {
        assert_eq!(plot_line(2, -3, 2, -3), vec![(2, -3)]);
    }

    #[test]
    fn horizontal_and_vertical_lines_include_both_ends() {
        assert_eq!(plot_line(0, 0, 3, 0), vec![(0, 0), (1, 0), (2, 0), (3, 0)]);
        assert_eq!(plot_line(0, 0, 0, -2), vec![(0, 0), (0, -1), (0, -2)]);
    }

    #[test]
    fn diagonal_line_steps_both_axes() {
        assert_eq!(plot_line(0, 0, -2, 2), vec![(0, 0), (-1, 1), (-2, 2)]);
    }

    #[test]
    fn steep_line_is_continuous_and_ends_at_target() {
        let points = plot_line(0, 0, 1, 3);
        assert_eq!(points.first(), Some(&(0, 0)));
        assert_eq!(points.last(), Some(&(1, 3)));
        assert_eq!(points.len(), 4);
        for pair in points.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            assert!((a.0 - b.0).abs() <= 1 && (a.1 - b.1).abs() <= 1);
        }
    }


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
