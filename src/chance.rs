//! How likely it is that some directions at random are so concentrated.

use crate::bessel::{j, scaled_i, zeros};
use std::f64::consts::FRAC_2_PI;

/// The chance that the mean of this many random directions has this length or more.
///
/// It is the test of Rayleigh, but with the exact distribution and not with an approximation:
/// with few directions, or when they are very concentrated, the usual ones are far from it.
pub(crate) fn uniform(count: u64, length: f64) -> f64 {
    if length.is_nan() {
        return length;
    }
    match count {
        0 | 1 => return 1.0,
        2 => return FRAC_2_PI * length.acos(),
        _ => {}
    }
    if length >= 1.0 {
        return 0.0;
    }
    if count < 100 {
        // The error of the series does not depend on the chance, so it needs one that is larger.
        let least = match count {
            3 => 1e-3,
            4 => 1e-5,
            5..=7 => 1e-7,
            _ => 1e-9,
        };
        let chance = walk(count, length);
        if chance > least {
            return chance.min(1.0);
        }
    }
    tail(count, length).min(1.0)
}

/// W. R. Bennett, "Distribution of the sum of randomly phased components", Quarterly of Applied
/// Mathematics 5, 1948: the series of Fourier and Bessel of a sum of random directions, which is
/// never longer than how many there are.
fn walk(count: u64, length: f64) -> f64 {
    #[allow(clippy::cast_precision_loss)]
    let count = count as f64;
    let mut sum = 0.0;
    for zero in zeros() {
        let x = zero / count;
        let j0 = j(0.0, x);
        // From here on, no term is larger than this.
        let bound = if x < 1.6 {
            j0
        } else {
            (FRAC_2_PI / x).sqrt().min(0.403)
        };
        if x > 1_000.0 || bound.powf(count) < 1e-14 {
            break;
        }
        sum += j0.powf(count) * j(1.0, zero * length) / (zero * j(1.0, zero).powi(2));
    }
    1.0 - 2.0 * length * sum
}

/// The saddlepoint method of H. E. Daniels, "Saddlepoint approximations in statistics", Annals of
/// Mathematical Statistics 25, 1954. With 20 directions the error is around 1 %, and it is less
/// with more of them, also if the chance is very small.
fn tail(count: u64, length: f64) -> f64 {
    let kappa = kappa(length);
    #[allow(clippy::cast_precision_loss)]
    let count = count as f64;
    let (rate, spread) = if length < 0.01 {
        // Here the exact formulas subtract numbers that are almost equal.
        let square = length * length;
        (square * (1.0 + square / 4.0), 1.0)
    } else {
        let less = missing(kappa);
        let rate = -kappa * less - scaled_i(0.0, kappa).ln();
        (rate, length / (kappa * slope(kappa, length)))
    };
    (-count * rate).exp() * spread.sqrt()
}

/// The concentration of the distribution of von Mises with a mean of this length.
pub(crate) fn kappa(length: f64) -> f64 {
    let less = 1.0 - length;
    if less <= 0.0 {
        return f64::INFINITY;
    }
    // A. Banerjee and others, "Clustering on the unit hypersphere using von Mises-Fisher
    // distributions", Journal of Machine Learning Research 6, 2005.
    let mut kappa = length * (2.0 - length * length) / (less * (1.0 + length));
    for _ in 0..20 {
        let step = (less - missing(kappa)) / slope(kappa, length);
        kappa -= step;
        if step.abs() <= 1e-14 * kappa {
            break;
        }
    }
    kappa
}

/// 1 − I₁(κ) / I₀(κ), without losing digits when κ is large.
fn missing(kappa: f64) -> f64 {
    if kappa < 200.0 {
        return 1.0 - scaled_i(1.0, kappa) / scaled_i(0.0, kappa);
    }
    let k = 1.0 / kappa;
    k * (0.5
        + k * (0.125
            + k * (0.125 + k * (25.0 / 128.0 + k * (13.0 / 32.0 + k * 1_073.0 / 1_024.0)))))
}

/// The derivative of I₁(κ) / I₀(κ), where it has this value.
fn slope(kappa: f64, length: f64) -> f64 {
    if kappa < 200.0 {
        return if kappa > 0.0 {
            1.0 - length / kappa - length * length
        } else {
            0.5
        };
    }
    let k = 1.0 / kappa;
    k * k
        * (0.5
            + k * (0.25
                + k * (0.375 + k * (25.0 / 32.0 + k * (65.0 / 32.0 + k * 3_219.0 / 512.0)))))
}

#[cfg(test)]
#[allow(clippy::unreadable_literal, clippy::excessive_precision)]
mod tests {
    use super::*;

    /// The count, the length, the exact chance, and the error that is accepted. With 3, it is from
    /// an integral, and with the others from the series with 34 digits in `mpmath`, or with 120,000
    /// terms in `SciPy`.
    const CHANCES: [(u64, f64, f64, f64); 23] = [
        (3, 0.3333333333333333, 0.75, 1e-5),
        (3, 0.9996666666666667, 0.000275687423578, 3e-2),
        (3, 0.9999666666666666, 2.75666744954e-5, 3e-2),
        (12, 0.4, 0.147194895247, 1e-5),
        (12, 0.9, 1.71555572337e-6, 1e-5),
        (20, 0.6, 0.000415951726226, 1e-5),
        (20, 0.8, 1.53683078819e-7, 1e-5),
        (20, 0.97, 9.18530680638e-16, 2e-2),
        (50, 0.3, 0.0104734856796, 1e-5),
        (50, 0.7, 4.5386585479e-13, 1e-3),
        (99, 0.2, 0.0186858388069, 1e-5),
        (99, 0.5, 3.39476841113e-12, 1e-3),
        (100, 0.05, 0.779652877837, 1e-4),
        (100, 0.4, 6.08616172606e-8, 3e-4),
        (1000, 0.03, 0.40667033632, 1e-4),
        (1000, 0.14, 2.81818682174e-9, 3e-4),
        (4, 0.7, 0.147540890393, 1e-4),
        (4, 0.99, 0.000767674942326, 1e-4),
        (5, 0.5, 0.305218922219, 1e-5),
        (5, 0.9, 0.0075967829601, 1e-5),
        (5, 0.99, 7.12763574814e-05, 1e-5),
        (7, 0.7, 0.0254853432685, 1e-5),
        (7, 0.999, 6.10438033455e-10, 2e-2),
    ];

    #[test]
    fn exact_chances() {
        for (count, length, chance, error) in CHANCES {
            let found = uniform(count, length);
            assert!(
                (found / chance - 1.0).abs() < error,
                "{count} {length}: {found} and not {chance}"
            );
        }
    }

    #[test]
    fn edges() {
        assert_eq!(
            [uniform(0, 0.0), uniform(1, 1.0)].map(f64::to_bits),
            [1.0_f64.to_bits(); 2]
        );
        for count in [2, 3, 4, 5, 8, 50, 99, 100, 5_000, 1 << 40, u64::MAX] {
            assert!((uniform(count, 0.0) - 1.0).abs() < 1e-9);
            assert!(uniform(count, 1.0).abs() < 1e-9);
            // It never goes up, also where the method changes, except for its error.
            let mut before = 1.0;
            for step in 1..200 {
                let chance = uniform(count, f64::from(step) / 200.0);
                assert!(
                    (0.0..=before * 1.03).contains(&chance),
                    "{count} {step}: {chance} after {before}"
                );
                before = chance;
            }
        }
        // Two directions: the angle between them has any value.
        assert!((uniform(2, 0.5) - 2.0 / 3.0).abs() < 1e-15);
    }

    /// For the smallest lengths there is another formula, that has to be the same.
    #[test]
    fn small_lengths() {
        let [before, after] = [0.01 - 1e-9, 0.01 + 1e-9].map(|length| uniform(5_000_000, length));
        assert!(
            after > 0.0 && (before / after - 1.0).abs() < 1e-3,
            "{before} {after}"
        );
    }

    /// From `mpmath`: I1(κ) / I0(κ), and κ.
    #[test]
    fn known_kappas() {
        for (length, expected) in [
            (0.004999937501041649, 0.01),
            (0.24249961258080194, 0.5),
            (0.8099852939565045, 3.0),
            (0.9888257387846646, 44.9999999999999),
            (0.9974842647123825, 199.000000000003),
            (0.9975093283142602, 201.000000000002),
            (0.9998999949989997, 5000.00000000215),
        ] {
            assert!(
                (kappa(length) / expected - 1.0).abs() < 1e-9,
                "{length}: {}",
                kappa(length)
            );
        }
        assert!(kappa(0.0).abs() < 1e-300);
        assert!(kappa(1.0).is_infinite());
    }
}
