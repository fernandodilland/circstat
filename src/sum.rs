/// A sum that also keeps what is lost by rounding, so that the values that cancel do cancel. It
/// is the method of A. Neumaier, 1974.
#[derive(Debug, Clone, Default)]
pub(crate) struct Sum {
    high: f64,
    low: f64,
}

impl Sum {
    pub(crate) fn add(&mut self, value: f64) {
        let sum = self.high + value;
        self.low += if self.high.abs() >= value.abs() {
            (self.high - sum) + value
        } else {
            (value - sum) + self.high
        };
        self.high = sum;
    }

    pub(crate) fn merge(&mut self, other: &Self) {
        self.add(other.high);
        self.low += other.low;
    }

    pub(crate) fn total(&self) -> f64 {
        self.high + self.low
    }
}
