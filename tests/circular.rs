//! The statistics against `SciPy`, and what has to be true for any values.

#![allow(
    missing_docs,
    clippy::float_cmp,
    clippy::unreadable_literal,
    clippy::excessive_precision,
    clippy::cast_precision_loss
)]

use circstat::{Circular, difference};
use proptest::prelude::*;
use rand::rngs::SmallRng;
use rand::{RngExt, SeedableRng};
use std::f64::consts::TAU;

/// The values, their period, and `circmean`, `circvar`, `circstd` and the κ of `vonmises.fit`.
const SCIPY: [(&[f64], f64, [f64; 4]); 8] = [
    (
        &[
            -851.01899160582275,
            -132.88389092382039,
            -1216.9194093455492,
            589.18380957816544,
            -850.55652370375788,
            587.50989072219693,
        ],
        360.0,
        [
            227.553119811827,
            0.0007223763811490258,
            2.1782005019684845,
            692.41022157919065,
        ],
    ),
    (
        &[
            -234.97410331116419,
            487.81120262536672,
            -949.93912771725309,
            486.33818398206262,
            847.29613319775251,
            -954.89047919325856,
        ],
        360.0,
        [
            126.94015159794296,
            0.00045690695553257665,
            1.7322123572108026,
            1094.5648759762307,
        ],
    ),
    (
        &[
            -9.5914466355279178,
            -41.973877937558775,
            -58.486749160431948,
            -7.0421417097138592,
            81.338629807913762,
        ],
        24.0,
        [
            12.407200932079,
            0.44213731394191891,
            4.1268606015502707,
            1.3538113882329283,
        ],
    ),
    (
        &[
            68.755994883596912,
            -3.6462001860934885,
            -51.005169734723296,
            -51.017208358416539,
            -3.9053942965712443,
            -27.527995089541392,
        ],
        24.0,
        [
            20.609085561130513,
            0.0037583452172684773,
            0.33147700280441778,
            133.2886961558674,
        ],
    ),
    (
        &[-10.091310470519581, -23.693000910869067, 10.840357360530366],
        7.0,
        [
            4.0179127849626486,
            0.01698410567104347,
            0.20621094912267762,
            29.695947336422364,
        ],
    ),
    (
        &[21.003453210569855, -24.337283093075801, -11.285631755472892],
        7.0,
        [
            2.8396234566424927,
            0.69823717031358123,
            1.7245755444863355,
            0.63328820438087918,
        ],
    ),
    (
        &[10.235207273611806, 10.196669775599666, -14.821394260808246],
        TAU,
        [
            3.9645492400545144,
            0.0011348584258282779,
            0.047655070354848228,
            440.83401731917667,
        ],
    ),
    (
        &[-8.398881251283143, 17.19441189294545, -8.5038458708634792],
        TAU,
        [
            4.2844735054722252,
            0.029935221387196731,
            0.24654584822899422,
            16.964908507051007,
        ],
    ),
];

#[test]
fn same_as_scipy() {
    for (values, period, [mean, variance, std_dev, kappa]) in SCIPY {
        let circular = Circular::new(period).unwrap().with(values.iter().copied());
        assert!(difference(circular.mean().unwrap(), mean, period).abs() < 1e-14 * period);
        assert!((1.0 - circular.concentration() - variance).abs() < 1e-14);
        assert!((circular.std_dev() / std_dev - 1.0).abs() < 1e-9);
        assert!((circular.kappa() / kappa - 1.0).abs() < 1e-9);
    }
}

#[test]
fn without_direction() {
    let none = |circular: Circular| {
        assert_eq!(circular.mean(), None);
        assert_eq!(circular.margin95(), None);
        assert_eq!(circular.concentration(), 0.0);
        assert_eq!(circular.std_dev(), f64::INFINITY);
        assert_eq!(circular.kappa(), 0.0);
        assert!((circular.rayleigh() - 1.0).abs() < 1e-12);
    };
    none(Circular::degrees());
    none(Circular::degrees().with([0.0, 180.0]));
    none(Circular::degrees().with([17.3, 197.3, 90.0, 270.0]));
    none(Circular::hours().with([1.1, 9.1, 17.1]));
    none(Circular::degrees().with((0..360_000).map(|value| f64::from(value) / 10.0 + 0.05)));
    // In this order, the sums are far from 0 before the last part, and what is lost by rounding
    // does not cancel.
    let part = |value: f64| Circular::degrees().with(std::iter::repeat_n(value, 300_000));
    let parts = [33.3, 153.3, 273.3];
    none(
        Circular::degrees().with(
            parts
                .iter()
                .flat_map(|value| std::iter::repeat_n(*value, 300_000)),
        ),
    );
    let mut merged = Circular::degrees();
    for value in parts {
        merged.merge(&part(value));
    }
    none(merged);
}

#[test]
fn around_zero() {
    assert_eq!(Circular::degrees().with([350.0, 10.0]).mean(), Some(0.0));
    assert_eq!(
        Circular::hours().with([23.5, 0.5, 23.0, 1.0]).mean(),
        Some(0.0)
    );
    assert_eq!(
        Circular::degrees().with([170.0, -170.0]).mean(),
        Some(180.0)
    );
    assert_eq!(Circular::degrees().with([-90.0]).mean(), Some(270.0));
}

#[test]
fn one_value() {
    let one = Circular::degrees().with([1e15 + 90.0]);
    assert!((one.mean().unwrap() - (1e15 + 90.0) % 360.0).abs() < 1e-9);
    assert_eq!(
        (one.count(), one.concentration(), one.std_dev()),
        (1, 1.0, 0.0)
    );
    assert_eq!((one.rayleigh(), one.kappa()), (1.0, f64::INFINITY));
    // One value cannot say how far the real mean is.
    assert_eq!(one.margin95(), None);
    let mut two = one.clone();
    two.add(1e15 + 90.0);
    assert!(two.margin95().unwrap() < 1e-5);
    // What never happened does not count, even if it is not a number.
    two.add_many(f64::NAN, 0);
    assert_eq!(two.count(), 2);
    assert!(two.mean().is_some());
}

/// The sine and the cosine are rounded, and not in the same way on every computer.
#[test]
fn equal_values_are_fully_concentrated() {
    for tenth in 0..3_600 {
        let value = f64::from(tenth) / 10.0;
        for times in [1, 2, 3, 7, 1_000_003] {
            let mut same = Circular::degrees();
            same.add_many(value, times);
            assert_eq!(
                (same.concentration(), same.std_dev(), same.kappa()),
                (1.0, 0.0, f64::INFINITY),
                "{times} times {value}"
            );
        }
    }
    // A real difference, although it is tiny, still counts.
    let close = Circular::degrees().with([10.0, 10.000_1]);
    assert!((close.std_dev() / 0.000_05 - 1.0).abs() < 0.01);
}

#[test]
fn not_valid() {
    for period in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        assert!(Circular::new(period).is_none());
        assert!(difference(1.0, 2.0, period).is_nan() || period != 0.0);
    }
    for value in [f64::NAN, f64::INFINITY] {
        let circular = Circular::degrees().with([1.0, value, 2.0]);
        assert_eq!(
            (circular.mean(), circular.margin95(), circular.count()),
            (None, None, 3)
        );
        assert!(circular.concentration().is_nan() && circular.std_dev().is_nan());
        assert!(circular.rayleigh().is_nan() && circular.kappa().is_nan());
        assert!(Circular::degrees().with([value]).rayleigh().is_nan());
    }
}

#[test]
fn largest_count() {
    let mut circular = Circular::degrees();
    circular.add_many(20.0, u64::MAX);
    circular.merge(&circular.clone());
    assert_eq!(circular.count(), u64::MAX);
    assert!(difference(circular.mean().unwrap(), 20.0, 360.0).abs() < 1e-12);
    assert_eq!(circular.rayleigh(), 0.0);
}

#[test]
fn two_peaks() {
    let values = [5.8, 6.1, 6.0, 6.3, 18.2, 17.9, 18.0, 17.7];
    assert!(Circular::hours().with(values).rayleigh() > 0.9);
    let half = Circular::new(12.0).unwrap().with(values);
    assert!(half.rayleigh() < 1e-4);
    assert!((half.mean().unwrap() - 6.0).abs() < 0.05);
}

/// A value with the distribution of von Mises, by discarding.
fn von_mises(kappa: f64, rng: &mut SmallRng) -> f64 {
    loop {
        let angle = rng.random_range(0.0..TAU);
        if rng.random::<f64>() < (kappa * (angle.cos() - 1.0)).exp() {
            return angle;
        }
    }
}

#[test]
fn margin_has_the_real_mean() {
    let mut rng = SmallRng::seed_from_u64(1);
    for (kappa, count, least) in [(1.0, 100, 0.935), (4.0, 50, 0.93), (4.0, 25, 0.92)] {
        let times = 4_000;
        let inside = (0..times).filter(|_| {
            let values = (0..count).map(|_| von_mises(kappa, &mut rng));
            let circular = Circular::radians().with(values);
            let distance = difference(0.0, circular.mean().unwrap(), TAU).abs();
            circular.margin95().is_none_or(|margin| distance <= margin)
        });
        let share = inside.count() as f64 / f64::from(times);
        assert!((least..0.965).contains(&share), "{kappa} {count}: {share}");
    }
}

#[test]
fn false_alarms() {
    let mut rng = SmallRng::seed_from_u64(2);
    for count in [3, 6, 150] {
        let times = 1_500;
        let low = (0..times).filter(|_| {
            let values = (0..count).map(|_| rng.random_range(0.0..24.0));
            Circular::hours().with(values).rayleigh() <= 0.05
        });
        let share = low.count() as f64 / f64::from(times);
        assert!((share - 0.05).abs() < 0.0255, "{count}: {share}");
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(60))]
    #[test]
    fn turning_changes_only_the_mean(
        values in prop::collection::vec(0.0..360.0, 1..40), turn in -720.0..720.0,
    ) {
        let before = Circular::degrees().with(values.iter().copied());
        let after = Circular::degrees().with(values.iter().map(|value| value + turn));
        let same = |a: f64, b: f64| (a - b).abs() < 1e-9 * (1.0 + b.abs());
        prop_assert!((before.concentration() - after.concentration()).abs() < 1e-13);
        if before.concentration() > 1e-3 && before.concentration() < 0.999 {
            let moved = difference(before.mean().unwrap(), after.mean().unwrap(), 360.0);
            prop_assert!(difference(moved, turn, 360.0).abs() < 1e-8);
            prop_assert!(same(before.std_dev(), after.std_dev()));
            prop_assert!(same(before.rayleigh(), after.rayleigh()));
            prop_assert!(same(before.kappa(), after.kappa()));
            match (before.margin95(), after.margin95()) {
                (Some(before), Some(after)) => prop_assert!((before - after).abs() < 1e-4),
                (None, None) => {}
                (before, after) => prop_assert!(before.or(after).unwrap() > 89.0),
            }
        }
    }

    #[test]
    fn in_parts(values in prop::collection::vec(-100.0..100.0, 0..40), cut in 0_usize..40) {
        let all = Circular::hours().with(values.iter().copied());
        let (first, second) = values.split_at(cut.min(values.len()));
        // The second part in degrees.
        let mut parts = Circular::hours().with(first.iter().copied());
        parts.merge(&Circular::degrees().with(second.iter().map(|hour| hour * 15.0)));
        prop_assert_eq!(all.count(), parts.count());
        prop_assert!((all.concentration() - parts.concentration()).abs() < 1e-13);
        if let (Some(a), Some(b)) = (all.mean(), parts.mean()) {
            prop_assert!(all.concentration() < 1e-3 || difference(a, b, 24.0).abs() < 1e-10);
            prop_assert!((0.0..24.0).contains(&a));
        }
    }

    #[test]
    fn many_are_one_by_one(hours in prop::collection::vec(0_u64..30, 24)) {
        let mut many = Circular::hours();
        let mut each = Circular::hours();
        for (hour, times) in (0_u32..).zip(&hours) {
            many.add_many(f64::from(hour), *times);
            each.extend((0..*times).map(|_| f64::from(hour)));
        }
        prop_assert_eq!(many.count(), each.count());
        prop_assert!((many.concentration() - each.concentration()).abs() < 1e-14);
    }

    #[test]
    fn short_side(from in -1e4..1e4, to in -1e4..1e4, period in 0.1..1e3) {
        let short = difference(from, to, period);
        prop_assert!(short.abs() <= period / 2.0);
        let turns = (from + short - to) / period;
        prop_assert!((turns - turns.round()).abs() * period < 1e-8);
    }

    #[test]
    fn any_numbers(values in prop::collection::vec(any::<f64>(), 0..20), period: f64) {
        if let Some(circular) = Circular::new(period) {
            let circular = circular.with(values);
            prop_assert!(circular.mean().is_none_or(|mean| (0.0..=period).contains(&mean)));
            let chance = circular.rayleigh();
            prop_assert!(chance.is_nan() || (0.0..=1.0).contains(&chance));
        }
    }
}
