//! The Bessel functions of order 0 and 1, with some 11 digits. The formulas are those of chapters
//! 9 and 10 of the NIST Handbook of Mathematical Functions.

use std::f64::consts::PI;

/// J of this order, 0 or 1, for a positive number.
pub(crate) fn j(order: f64, x: f64) -> f64 {
    if x < 14.0 {
        return series(order, x, -1.0);
    }
    let (sin, cos) = (x - (order / 2.0 + 0.25) * PI).sin_cos();
    // Each term is multiplied by the next one of these.
    let turn = [cos, -sin, -cos, sin].into_iter().cycle();
    let sum: f64 = asymptotic(order, x)
        .zip(turn)
        .map(|(term, turn)| term * turn)
        .sum();
    (2.0 / (PI * x)).sqrt() * sum
}

/// I of this order, 0 or 1, divided by the exponential of the number, that is positive.
pub(crate) fn scaled_i(order: f64, x: f64) -> f64 {
    if x < 30.0 {
        return series(order, x, 1.0) * (-x).exp();
    }
    let sum: f64 = asymptotic(order, x)
        .zip([1.0, -1.0].into_iter().cycle())
        .map(|(a, b)| a * b)
        .sum();
    sum / (2.0 * PI * x).sqrt()
}

/// The power series, where the sign is the only difference between J and I.
fn series(order: f64, x: f64, sign: f64) -> f64 {
    let square = sign * x * x / 4.0;
    let mut term = if order > 0.0 { x / 2.0 } else { 1.0 };
    let (mut sum, mut index) = (term, 1.0);
    while term.abs() > 1e-17 * sum.abs() && index < 200.0 {
        term *= square / (index * (index + order));
        sum += term;
        index += 1.0;
    }
    sum
}

/// The terms of the asymptotic expansion for large numbers, while they get smaller.
fn asymptotic(order: f64, x: f64) -> impl Iterator<Item = f64> {
    let (mut term, mut odd) = (1.0_f64, 1.0);
    std::iter::from_fn(move || {
        let now = term;
        term *= (4.0 * order * order - odd * odd) / ((odd + 1.0) * 4.0 * x);
        odd += 2.0;
        if term.abs() > now.abs() {
            term = 0.0;
        }
        (now.abs() > 1e-17).then_some(now)
    })
}

/// The zeros of J₀, from the first one.
pub(crate) fn zeros() -> impl Iterator<Item = f64> {
    (1_u32..).map(|index| {
        // The expansion of McMahon. The first ones also need some steps of Newton.
        let base = (f64::from(index) - 0.25) * PI;
        let eighth = 1.0 / (8.0 * base);
        let guess =
            base + eighth - 124.0 / 3.0 * eighth.powi(3) + 120_928.0 / 15.0 * eighth.powi(5);
        let steps = if index < 20 { 3 } else { 0 };
        (0..steps).fold(guess, |zero, _| zero + j(0.0, zero) / j(1.0, zero))
    })
}

#[cfg(test)]
#[allow(clippy::unreadable_literal, clippy::excessive_precision)]
mod tests {
    use super::*;

    /// From `mpmath`, with 40 digits.
    #[test]
    fn known_values() {
        let near = |a: f64, b: f64, error: f64| assert!((a - b).abs() < error, "{a} and not {b}");
        for (x, j0, j1) in J {
            near(j(0.0, x), j0, 1e-11);
            near(j(1.0, x), j1, 1e-11);
        }
        for (x, i0, i1) in I {
            near(scaled_i(0.0, x) / i0, 1.0, 1e-13);
            near(scaled_i(1.0, x) / i1, 1.0, 1e-13);
        }
        for (index, zero, j1) in ZEROS {
            let found = zeros().nth(index - 1).unwrap();
            near(found, zero, 1e-11);
            near(j(1.0, found), j1, 1e-11);
        }
    }

    const J: [(f64, f64, f64); 7] = [
        (0.001, 0.99999975000001562, 4.999999375000026e-4),
        (1.0, 0.76519768655796655, 0.44005058574493352),
        (5.5, -6.8438694178191968e-3, -0.34143821542904335),
        (13.9, 0.18357985545786967, 0.11652489036905633),
        (14.1, 0.15695287703260118, 0.14878435129739391),
        (100.0, 0.019985850304223122, -0.077145352014112158),
        (9000.25, -3.06036197171123e-3, 7.833587073274957e-3),
    ];
    const I: [(f64, f64, f64); 6] = [
        (0.001, 0.99900074958351556, 4.9950031235422134e-4),
        (1.0, 0.46575960759364044, 0.20791041534970845),
        (12.5, 0.1140219294622889, 0.10936143099065089),
        (29.9, 0.073269219046001906, 0.072033374911868786),
        (30.1, 0.073023294131060944, 0.071799854351014335),
        (5000.0, 5.6420368987445887e-3, 5.6414726668388859e-3),
    ];
    const ZEROS: [(usize, f64, f64); 4] = [
        (1, 2.4048255576957728, 0.51914749728946679),
        (2, 5.5200781102863106, -0.34026480655836815),
        (10, 30.634606468431975, -0.14416597768637321),
        (2000, 6282.3999289130437, -0.010066471595034402),
    ];
}
