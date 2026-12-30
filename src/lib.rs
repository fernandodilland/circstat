//! Statistics of angles, hours of the day and everything that starts again.
//!
//! The mean of 23:50 and 0:10 is not noon, and the one of 350° and 10° is not 180°. The usual
//! formulas do not say that something is wrong. [`Circular`] has the correct ones.
//!
//! ```
//! use circstat::Circular;
//!
//! // When a server failed, in hours.
//! let failures = Circular::hours().with([23.8, 0.2, 0.5, 23.1, 1.3, 22.9]);
//!
//! let mean = failures.mean().unwrap();
//! assert!((mean - 0.0).abs() < 0.1 || (mean - 24.0).abs() < 0.1);
//!
//! // Is it by chance? Less than once every 1,000 times.
//! assert!(failures.rayleigh() < 0.001);
//! ```
//!
//! This is an independent implementation of the main functions of [CircStat], the toolbox of P.
//! Berens for MATLAB ("`CircStat`: a MATLAB toolbox for circular statistics", Journal of Statistical
//! Software 31(10), 2009):
//!
//! | `CircStat` | Here |
//! |---|---|
//! | `circ_mean` | [`mean`](Circular::mean) |
//! | `circ_r` | [`concentration`](Circular::concentration) |
//! | `circ_std` (the second one, `s0`) | [`std_dev`](Circular::std_dev) |
//! | `circ_confmean` | [`margin95`](Circular::margin95) |
//! | `circ_rtest` | [`rayleigh`](Circular::rayleigh) |
//! | `circ_kappa` | [`kappa`](Circular::kappa) |
//! | `circ_dist` | [`difference`] |
//!
//! # Method
//!
//! The definitions are those of K. V. Mardia and P. E. Jupp, "Directional statistics", 2000, and
//! the margin of the mean is that of N. I. Fisher, "Statistical analysis of circular data",
//! 1993, for 25 values or more. `rayleigh` is not the usual approximation: with fewer than 100
//! values it adds a series of W. R. Bennett (1948) that is exact, and with more, or if the chance
//! is very small, it uses the saddlepoint method of H. E. Daniels (1954).
//!
//! [CircStat]: https://github.com/circstat/circstat-matlab

mod bessel;
mod chance;
mod sum;

use std::f64::consts::TAU;
use sum::Sum;

/// Values in a circle, such as angles or hours of the day.
///
/// It only keeps some sums, so it can count any number of values, one by one.
///
/// ```
/// use circstat::Circular;
///
/// // 23:48, 0:12 and 0:30.
/// let failures = Circular::hours().with([23.8, 0.2, 0.5]);
///
/// assert!((failures.mean().unwrap() - 0.1666).abs() < 1e-3);
/// assert!(failures.rayleigh() < 0.02);
/// ```
#[derive(Debug, Clone)]
pub struct Circular {
    period: f64,
    count: u64,
    /// The sums of the cosines and sines of the angles.
    sums: [Sum; 2],
    /// The same, for twice the angles.
    double: [Sum; 2],
}

impl Circular {
    /// Values that start again after `period`: 7 for the days of the week, or 365.25 for the days
    /// of the year.
    ///
    /// Returns `None` if it is not a number over 0.
    ///
    /// To look for two peaks at opposite sides, such as at 6:00 and 18:00, use half of the
    /// period: 12 for hours.
    #[must_use]
    pub fn new(period: f64) -> Option<Self> {
        (period > 0.0 && period.is_finite()).then(|| Self::with_period(period))
    }

    /// Angles in degrees.
    #[must_use]
    pub fn degrees() -> Self {
        Self::with_period(360.0)
    }

    /// Angles in radians.
    #[must_use]
    pub fn radians() -> Self {
        Self::with_period(TAU)
    }

    /// Hours of the day, with decimals: 6.5 is 6:30.
    #[must_use]
    pub fn hours() -> Self {
        Self::with_period(24.0)
    }

    fn with_period(period: f64) -> Self {
        Self {
            period,
            count: 0,
            sums: Default::default(),
            double: Default::default(),
        }
    }

    /// Adds all these values.
    #[must_use]
    pub fn with(mut self, values: impl IntoIterator<Item = f64>) -> Self {
        self.extend(values);
        self
    }

    /// Adds a value. It can be negative, or more than the period.
    ///
    /// If it is not a finite number, neither will be the results.
    pub fn add(&mut self, value: f64) {
        self.add_many(value, 1);
    }

    /// Adds the same value many times, as when there is only a count for each hour.
    pub fn add_many(&mut self, value: f64, times: u64) {
        if times == 0 {
            return;
        }
        let angle = value % self.period / self.period * TAU;
        #[allow(clippy::cast_precision_loss)]
        let weight = times as f64;
        for (sums, angle) in [(&mut self.sums, angle), (&mut self.double, 2.0 * angle)] {
            let (sin, cos) = angle.sin_cos();
            sums[0].add(cos * weight);
            sums[1].add(sin * weight);
        }
        self.count = self.count.saturating_add(times);
    }

    /// Adds the values that another one has, as if they had been added here.
    ///
    /// If the periods are different, they are converted: 6 hours are 90 degrees.
    pub fn merge(&mut self, other: &Self) {
        let sums = self.sums.iter_mut().chain(&mut self.double);
        for (sum, other) in sums.zip(other.sums.iter().chain(&other.double)) {
            sum.merge(other);
        }
        self.count = self.count.saturating_add(other.count);
    }

    /// How many values there are.
    #[must_use]
    pub fn count(&self) -> u64 {
        self.count
    }

    /// The mean direction, from 0 to the period.
    ///
    /// Returns `None` if there is no direction: without values, or if they cancel, as 0° and
    /// 180° do. If they almost cancel there is a mean, but it says little: see
    /// [`concentration`](Self::concentration) and [`margin95`](Self::margin95).
    #[must_use]
    pub fn mean(&self) -> Option<f64> {
        let [cos, sin] = self.direction();
        let turns = sin.atan2(cos) / TAU;
        let mean = if turns < 0.0 { turns + 1.0 } else { turns } * self.period;
        (cos != 0.0 || sin != 0.0)
            .then_some(mean)
            .filter(|mean| mean.is_finite())
    }

    /// From 0, if the values cancel, to 1, if all of them are the same. It is known as the mean
    /// resultant length, or R̄.
    #[must_use]
    pub fn concentration(&self) -> f64 {
        let [cos, sin] = self.direction();
        let length = cos.hypot(sin);
        // Equal values give 1 only up to the rounding of the sine and the cosine, which depends on
        // the computer. If it is not a number, it stays that way.
        if length > 1.0 - 1e-15 { 1.0 } else { length }
    }

    /// The circular standard deviation, in the units of the period. It is similar to the usual
    /// one if the values are close together, and infinite if they cancel.
    #[must_use]
    pub fn std_dev(&self) -> f64 {
        (-2.0 * self.concentration().ln()).abs().sqrt() / TAU * self.period
    }

    /// The real mean is at this distance or less of [`mean`](Self::mean), with a confidence of
    /// 95 %.
    ///
    /// Returns `None` if it could be anywhere, or if there is only one value, that says nothing
    /// about it. It needs some 25 values: with fewer, the confidence is lower than that.
    #[must_use]
    pub fn margin95(&self) -> Option<f64> {
        if self.count < 2 {
            return None;
        }
        let [cos, sin] = self.direction();
        let length = self.concentration();
        // The mean square of the sine of the distances to the mean.
        let double = self.double.each_ref().map(|sum| self.average(sum));
        let (cos, sin) = (cos / length, sin / length);
        let along = double[0] * (cos * cos - sin * sin) + double[1] * 2.0 * sin * cos;
        #[allow(clippy::cast_precision_loss)]
        let error = ((1.0 - along).max(0.0) / 2.0 / self.count as f64).sqrt() / length;
        let sine = 1.959_964 * error;
        (sine < 1.0).then(|| sine.asin() / TAU * self.period)
    }

    /// The test of Rayleigh: the chance to see this concentration, or more, if all the
    /// directions were equally likely. If it is very small, the values do concentrate.
    ///
    /// It also works with few values, where the usual formula fails. It only sees one peak: to look for two at opposite sides,
    /// use half of the period in [`new`](Self::new).
    #[must_use]
    pub fn rayleigh(&self) -> f64 {
        chance::uniform(self.count, self.concentration())
    }

    /// The parameter κ of the distribution of von Mises, the "normal" one of the circle, that
    /// makes these values more likely. The other one is the [`mean`](Self::mean).
    ///
    /// It is from 0 to infinity, and with few values it is usually higher than the real one.
    #[must_use]
    pub fn kappa(&self) -> f64 {
        chance::kappa(self.concentration())
    }

    /// The mean of the cosines and of the sines, where what is only rounding is 0.
    fn direction(&self) -> [f64; 2] {
        self.sums.each_ref().map(|sum| {
            let average = self.average(sum);
            if average.abs() < 1e-14 { 0.0 } else { average }
        })
    }

    fn average(&self, sum: &Sum) -> f64 {
        #[allow(clippy::cast_precision_loss)]
        let count = self.count.max(1) as f64;
        sum.total() / count
    }
}

impl Extend<f64> for Circular {
    fn extend<T: IntoIterator<Item = f64>>(&mut self, values: T) {
        values.into_iter().for_each(|value| self.add(value));
    }
}

/// How much has to be added to `from` to get to `to`, by the short side. It goes from minus half
/// of the period, to half of it.
///
/// ```
/// assert_eq!(circstat::difference(350.0, 10.0, 360.0), 20.0);
/// assert_eq!(circstat::difference(1.0, 22.5, 24.0), -2.5);
/// ```
#[must_use]
pub fn difference(from: f64, to: f64, period: f64) -> f64 {
    let rest = (to % period - from % period) % period;
    if rest > period / 2.0 {
        rest - period
    } else if rest <= -period / 2.0 {
        rest + period
    } else {
        rest
    }
}
