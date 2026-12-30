# circstat

[English](../README.md) · **Español** · [Português](README.pt-BR.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/circstat?style=social&logo=rust)](https://crates.io/crates/circstat)
[![crates.io downloads](https://img.shields.io/crates/d/circstat?style=social&logo=rust)](https://crates.io/crates/circstat)
[![docs.rs](https://img.shields.io/docsrs/circstat?style=social&logo=docsdotrs)](https://docs.rs/circstat)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/circstat/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/circstat/actions/workflows/ci.yml)

Estadística de ángulos, horas del día y lo que vuelve a empezar cada cierto tiempo: el promedio,
la desviación, y si los valores de verdad se concentran o es casualidad.

Es una implementación independiente de las funciones principales de
[CircStat](https://github.com/circstat/circstat-matlab), la herramienta de Philipp Berens para MATLAB.

```rust
use circstat::Circular;

let logins = Circular::hours().with([22.4, 23.1, 0.3, 1.8, 23.7, 21.9, 0.9, 23.5, 2.2, 22.8]);

logins.mean();     // Some(23.85), 23:51
logins.margin95(); // Some(0.87), 52 minutes
logins.std_dev();  // 1.4 hours
logins.rayleigh(); // 0.000002
```

El promedio normal de esas horas es 14:16, cuando nadie entra, y nada avisa que está mal. Lo mismo
pasa con el viento, brújulas, fases, colores, días de la semana o ángulos de moléculas.

## Uso

```sh
cargo add circstat
```

- Empieza con `Circular::hours()`, `degrees()`, `radians()`, o `new(periodo)` para cualquier otro,
  como 7 para los días de la semana. Después usa `with`, `add`, o `add_many` si solo hay una cuenta
  por hora.
- Solo guarda unas sumas, así que puede contar sin fin. `merge` junta lo que tienen varios hilos o
  servidores.
- `mean` devuelve `None` si no hay dirección, como con 0° y 180°, y no un ángulo que sale del
  redondeo.
- `rayleigh` es la probabilidad de ver esa concentración si cualquier hora fuera igual de probable.
- `difference(350.0, 10.0, 360.0)` es 20: de un ángulo al otro por el lado corto.

La documentación tiene el nombre de cada función en CircStat.

## La prueba de Rayleigh no usa la fórmula de siempre

Las fórmulas de siempre son aproximaciones, y fallan con pocos valores. Con 8 valores y una
concentración de 0.9, la probabilidad es 0.00021, y la fórmula de CircStat da 0.00035. Con 20
valores y 0.97, es más de 900 veces la real. Aquí:

| Valores | Error |
|---|---|
| 5 a 99 | menos de 0.01 %, o 2 % si la probabilidad es menor que 0.0000001 |
| 100 o más | menos de 0.03 % |
| 3 y 4 | menos de 1 %, o 3 % si la probabilidad es menor que 0.001 |

Toma de 0.6 µs a 0.5 ms. Agregar un valor toma 60 ns.

## Antes de usarla

- La prueba solo ve un pico. Con tantas entradas a las 6:00 como a las 18:00 dice que no hay
  concentración. Para buscar dos picos opuestos, usa la mitad del periodo: `new(12.0)` para horas.
- `margin95` necesita unos 25 valores. En simulaciones, el promedio real quedó dentro del 93 al 94 %
  de las veces con 25, del 90 al 92 % con 10, y del 85 al 89 % con 5.
- `rayleigh` espera valores con decimales. Si están redondeados a horas completas y son pocos, se
  repiten por casualidad más de lo que espera.
- Un valor que no es un número hace que los resultados tampoco lo sean, o que sean `None`.
- No tiene la mediana, pruebas entre grupos ni direcciones en el espacio.

## Cómo se prueba

- `rayleigh`: 64 valores de 3 a 1,000 direcciones, contra `mpmath` con 34 cifras y SciPy. Con 60,000
  muestras al azar de 3 a 200 valores, las falsas alarmas son las que promete.
- El promedio, la desviación, la concentración y κ: 300 muestras al azar contra SciPy, con 11 cifras
  iguales o más.
- Girar todos los valores gira el promedio y no cambia lo demás. Por partes, el resultado es el
  mismo.

## Versión mínima de Rust

Rust 1.88. No depende de ninguna otra.

## Cómo contribuir

Los reportes de errores, las ideas y los pull requests son bienvenidos. Primero lee
[CONTRIBUTING.md](../CONTRIBUTING.md), y usa
[Discussions](https://github.com/fernandodilland/circstat/discussions) para las preguntas.

## Licencia

[circstat](https://github.com/fernandodilland/circstat) se publica bajo la [licencia MIT](../LICENSE).
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).
