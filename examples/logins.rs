//! Is there an hour at which the users sign in? The usual mean says 14:16.

use circstat::Circular;

fn main() {
    // Hours, with decimals.
    let hours = [22.4, 23.1, 0.3, 1.8, 23.7, 21.9, 0.9, 23.5, 2.2, 22.8];

    let usual = hours.iter().sum::<f64>() / 10.0;
    println!("usual mean: {}", clock(usual));

    let logins = Circular::hours().with(hours);
    if let (Some(mean), Some(margin)) = (logins.mean(), logins.margin95()) {
        println!(
            "mean: {}, plus or minus {:.0} minutes",
            clock(mean),
            margin * 60.0
        );
    }
    println!("standard deviation: {:.1} hours", logins.std_dev());
    println!("by chance: {:.6}", logins.rayleigh());

    // Only how many there are in each hour, with two peaks: at 9 and at 21.
    let mut counts = Circular::hours();
    let mut half = Circular::new(12.0).unwrap_or_else(Circular::hours);
    for (hour, times) in [(8.5, 12), (9.5, 14), (14.5, 3), (20.5, 11), (21.5, 13)] {
        counts.add_many(hour, times);
        half.add_many(hour, times);
    }
    println!(
        "one peak: {:.2}, two peaks: {:.1e}",
        counts.rayleigh(),
        half.rayleigh()
    );
}

fn clock(hours: f64) -> String {
    let minutes = (hours * 60.0).round() % (24.0 * 60.0);
    format!("{:02}:{:02}", (minutes / 60.0).floor(), minutes % 60.0)
}
