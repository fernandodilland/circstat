# circstat

[English](../README.md) · [Español](README.es.md) · [Português](README.pt-BR.md) · [Français](README.fr.md) · **Deutsch** · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/circstat?style=social&logo=rust)](https://crates.io/crates/circstat)
[![crates.io downloads](https://img.shields.io/crates/d/circstat?style=social&logo=rust)](https://crates.io/crates/circstat)
[![docs.rs](https://img.shields.io/docsrs/circstat?style=social&logo=docsdotrs)](https://docs.rs/circstat)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/circstat/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/circstat/actions/workflows/ci.yml)

Statistik für Winkel, Uhrzeiten und alles, was wieder von vorn beginnt: der Mittelwert, die
Streuung und ob sich die Werte wirklich häufen oder ob es Zufall ist.

Dies ist eine unabhängige Implementierung der wichtigsten Funktionen von
[CircStat](https://github.com/circstat/circstat-matlab), der Toolbox von Philipp Berens für MATLAB.

```rust
use circstat::Circular;

let logins = Circular::hours().with([22.4, 23.1, 0.3, 1.8, 23.7, 21.9, 0.9, 23.5, 2.2, 22.8]);

logins.mean();     // Some(23.85), 23:51
logins.margin95(); // Some(0.87), 52 minutes
logins.std_dev();  // 1.4 hours
logins.rayleigh(); // 0.000002
```

Der gewöhnliche Mittelwert dieser Uhrzeiten ist 14:16, wenn sich niemand anmeldet, und nichts
sagt, dass er falsch ist. Dasselbe passiert bei Wind, Kompassen, Phasen, Farben, Wochentagen
oder Winkeln von Molekülen.

## Verwendung

```sh
cargo add circstat
```

- Beginne mit `Circular::hours()`, `degrees()`, `radians()` oder `new(period)` für alles andere,
  etwa 7 für die Wochentage. Verwende dann `with`, `add` oder `add_many`, wenn es nur eine
  Anzahl je Stunde gibt.
- Es behält nur einige Summen, kann also endlos weiterzählen. `merge` führt zusammen, was
  mehrere Threads oder Server haben.
- `mean` gibt `None` zurück, wenn es keine Richtung gibt, wie bei 0° und 180°, und keinen
  Winkel, der durch Runden entsteht.
- `rayleigh` ist die Wahrscheinlichkeit, diese Häufung zu sehen, wenn alle Uhrzeiten gleich
  wahrscheinlich wären.
- `difference(350.0, 10.0, 360.0)` ist 20: von einem Winkel zum anderen auf dem kurzen Weg.

Die Dokumentation nennt den Namen jeder Funktion in CircStat.

## Der Rayleigh-Test verwendet nicht die übliche Formel

Die üblichen Formeln sind Näherungen und liegen bei wenigen Werten falsch. Bei 8 Werten und
einer Konzentration von 0,9 beträgt die Wahrscheinlichkeit 0,00021, und die Formel von
CircStat liefert 0,00035. Bei 20 Werten und 0,97 ist es mehr als das 900-Fache der echten.
Hier:

| Werte | Fehler |
|---|---|
| 5 bis 99 | weniger als 0,01 %, oder 2 %, wenn die Wahrscheinlichkeit unter 0,0000001 liegt |
| 100 oder mehr | weniger als 0,03 % |
| 3 und 4 | weniger als 1 %, oder 3 %, wenn die Wahrscheinlichkeit unter 0,001 liegt |

Er dauert 0,6 µs bis 0,5 ms. Einen Wert hinzuzufügen dauert 60 ns.

## Bevor du es verwendest

- Der Test sieht nur einen Gipfel. Bei ebenso vielen Anmeldungen um 6:00 wie um 18:00 sagt er,
  dass es keine Häufung gibt. Um nach zwei gegenüberliegenden Gipfeln zu suchen, nimm die
  halbe Periode: `new(12.0)` für Stunden.
- `margin95` braucht etwa 25 Werte. In Simulationen lag der echte Mittelwert bei 25 in 93 bis
  94 % der Fälle innerhalb, bei 10 in 90 bis 92 % und bei 5 in 85 bis 89 %.
- `rayleigh` erwartet Werte mit Nachkommastellen. Sind sie auf ganze Stunden gerundet und gibt
  es wenige, wiederholen sie sich durch Zufall öfter, als er erwartet.
- Wenn ein Wert keine Zahl ist, sind auch die Ergebnisse keine Zahlen oder `None`.
- Es hat weder den Median noch Tests zwischen Gruppen noch Richtungen im Raum.

## Wie es getestet wird

- `rayleigh`: 64 Werte von 3 bis 1.000 Richtungen, gegen `mpmath` mit 34 Stellen und SciPy.
  Bei 60.000 zufälligen Stichproben von 3 bis 200 Werten sind die falschen Alarme die, die er
  verspricht.
- Mittelwert, Streuung, Konzentration und κ: 300 zufällige Stichproben gegen SciPy, mit 11
  oder mehr übereinstimmenden Stellen.
- Alle Werte zu drehen dreht den Mittelwert und ändert den Rest nicht. Sie in Teilen
  hinzuzufügen ergibt dasselbe Ergebnis.

## Minimal unterstützte Rust-Version

Rust 1.88. Das Crate hat keine Abhängigkeiten.

## Mitwirken

Fehlerberichte, Ideen und Pull Requests sind willkommen. Lies zuerst
[CONTRIBUTING.md](../CONTRIBUTING.md) und nutze die
[Discussions](https://github.com/fernandodilland/circstat/discussions) für
Fragen.

## Lizenz

[circstat](https://github.com/fernandodilland/circstat) wird unter der
[MIT-Lizenz](../LICENSE) veröffentlicht.
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).
