# circstat

**English** · [Español](docs/README.es.md) · [Português](docs/README.pt-BR.md) · [Français](docs/README.fr.md) · [Deutsch](docs/README.de.md) · [日本語](docs/README.ja.md) · [简体中文](docs/README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](LICENSE)
[![crates.io version](https://img.shields.io/crates/v/circstat?style=social&logo=rust)](https://crates.io/crates/circstat)
[![crates.io downloads](https://img.shields.io/crates/d/circstat?style=social&logo=rust)](https://crates.io/crates/circstat)
[![docs.rs](https://img.shields.io/docsrs/circstat?style=social&logo=docsdotrs)](https://docs.rs/circstat)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/circstat/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/circstat/actions/workflows/ci.yml)

Statistics of angles, hours of the day and everything that starts again: the mean, the deviation,
and if the values really concentrate or it is by chance.

This is an independent implementation of the main functions of
[CircStat](https://github.com/circstat/circstat-matlab), the toolbox of Philipp Berens for MATLAB.

```rust
use circstat::Circular;

let logins = Circular::hours().with([22.4, 23.1, 0.3, 1.8, 23.7, 21.9, 0.9, 23.5, 2.2, 22.8]);

logins.mean();     // Some(23.85), 23:51
logins.margin95(); // Some(0.87), 52 minutes
logins.std_dev();  // 1.4 hours
logins.rayleigh(); // 0.000002
```

The usual mean of those hours is 14:16, when nobody signs in, and nothing says that it is wrong. The
same happens with wind, compasses, phases, colors, days of the week, or angles of molecules.

## Usage

```sh
cargo add circstat
```

- Start with `Circular::hours()`, `degrees()`, `radians()`, or `new(period)` for any other one, such
  as 7 for the days of the week. Then use `with`, `add`, or `add_many` if there is only a count for
  each hour.
- It only keeps some sums, so it can count without end. `merge` puts together what several threads
  or servers have.
- `mean` returns `None` if there is no direction, as with 0° and 180°, and not an angle that comes
  from rounding.
- `rayleigh` is the chance to see that concentration if all the hours were equally likely.
- `difference(350.0, 10.0, 360.0)` is 20: from one angle to the other by the short side.

The documentation has the name of each function in CircStat.

## The test of Rayleigh does not use the usual formula

The usual formulas are approximations, and are wrong with few values. With 8 values and a
concentration of 0.9, the chance is 0.00021, and the formula of CircStat gives 0.00035. With 20
values and 0.97, it is more than 900 times the real one. Here:

| Values | Error |
|---|---|
| 5 to 99 | less than 0.01 %, or 2 % if the chance is under 0.0000001 |
| 100 or more | less than 0.03 % |
| 3 and 4 | less than 1 %, or 3 % if the chance is under 0.001 |

It takes from 0.6 µs to 0.5 ms. Adding a value takes 60 ns.

## Before you use it

- The test only sees one peak. With as many sign-ins at 6:00 as at 18:00 it says that there is no
  concentration. To look for two opposite peaks, use half of the period: `new(12.0)` for hours.
- `margin95` needs some 25 values. In simulations, the real mean was inside 93 to 94 % of the time
  with 25, 90 to 92 % with 10, and 85 to 89 % with 5.
- `rayleigh` expects values with decimals. If they are rounded to whole hours and there are few,
  they repeat by chance more than what it expects.
- If a value is not a number, the results are not numbers either, or are `None`.
- It does not have the median, tests between groups, or directions in space.

## How it is tested

- `rayleigh`: 64 values from 3 to 1,000 directions, against `mpmath` with 34 digits and SciPy. With
  60,000 random samples of 3 to 200 values, the false alarms are the ones that it promises.
- The mean, the deviation, the concentration and κ: 300 random samples against SciPy, with 11 equal
  digits or more.
- Turning all the values turns the mean and does not change the rest. Adding them in parts gives the
  same result.

## Minimum supported Rust version

Rust 1.88. The crate does not depend on any other.

## Contributing

Bug reports, ideas and pull requests are welcome. Read
[CONTRIBUTING.md](CONTRIBUTING.md) first, and use
[Discussions](https://github.com/fernandodilland/circstat/discussions) for questions.

## License

[circstat](https://github.com/fernandodilland/circstat) is released under the [MIT license](LICENSE).
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).
