# circstat

[English](../README.md) · [Español](README.es.md) · **Português** · [Français](README.fr.md) · [Deutsch](README.de.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/circstat?style=social&logo=rust)](https://crates.io/crates/circstat)
[![crates.io downloads](https://img.shields.io/crates/d/circstat?style=social&logo=rust)](https://crates.io/crates/circstat)
[![docs.rs](https://img.shields.io/docsrs/circstat?style=social&logo=docsdotrs)](https://docs.rs/circstat)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/circstat/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/circstat/actions/workflows/ci.yml)

Estatística de ângulos, horas do dia e tudo o que recomeça: a média, o desvio, e se os valores
realmente se concentram ou se é por acaso.

É uma implementação independente das principais funções do
[CircStat](https://github.com/circstat/circstat-matlab), a toolbox de Philipp Berens para MATLAB.

```rust
use circstat::Circular;

let logins = Circular::hours().with([22.4, 23.1, 0.3, 1.8, 23.7, 21.9, 0.9, 23.5, 2.2, 22.8]);

logins.mean();     // Some(23.85), 23:51
logins.margin95(); // Some(0.87), 52 minutes
logins.std_dev();  // 1.4 hours
logins.rayleigh(); // 0.000002
```

A média comum dessas horas é 14:16, quando ninguém faz login, e nada avisa que está errada. O
mesmo acontece com vento, bússolas, fases, cores, dias da semana ou ângulos de moléculas.

## Uso

```sh
cargo add circstat
```

- Comece com `Circular::hours()`, `degrees()`, `radians()`, ou `new(period)` para qualquer
  outro, como 7 para os dias da semana. Depois use `with`, `add`, ou `add_many` se só há uma
  contagem para cada hora.
- Ele guarda apenas algumas somas, então pode contar sem fim. `merge` junta o que várias
  threads ou servidores têm.
- `mean` devolve `None` se não há direção, como com 0° e 180°, e não um ângulo que sai do
  arredondamento.
- `rayleigh` é a probabilidade de ver essa concentração se todas as horas fossem igualmente
  prováveis.
- `difference(350.0, 10.0, 360.0)` é 20: de um ângulo ao outro pelo lado curto.

A documentação traz o nome de cada função no CircStat.

## O teste de Rayleigh não usa a fórmula habitual

As fórmulas habituais são aproximações, e erram com poucos valores. Com 8 valores e uma
concentração de 0,9, a probabilidade é 0,00021, e a fórmula do CircStat dá 0,00035. Com 20
valores e 0,97, é mais de 900 vezes a real. Aqui:

| Valores | Erro |
|---|---|
| 5 a 99 | menos de 0,01 %, ou 2 % se a probabilidade é menor que 0,0000001 |
| 100 ou mais | menos de 0,03 % |
| 3 e 4 | menos de 1 %, ou 3 % se a probabilidade é menor que 0,001 |

Leva de 0,6 µs a 0,5 ms. Adicionar um valor leva 60 ns.

## Antes de usar

- O teste só enxerga um pico. Com tantos logins às 6:00 quanto às 18:00, ele diz que não há
  concentração. Para procurar dois picos opostos, use metade do período: `new(12.0)` para
  horas.
- `margin95` precisa de uns 25 valores. Em simulações, a média real ficou dentro da margem em
  93 a 94 % das vezes com 25, 90 a 92 % com 10 e 85 a 89 % com 5.
- `rayleigh` espera valores com casas decimais. Se estão arredondados para horas inteiras e são
  poucos, eles se repetem por acaso mais do que ele espera.
- Se um valor não é um número, os resultados também não são números, ou são `None`.
- Ele não tem a mediana, testes entre grupos nem direções no espaço.

## Como é testado

- `rayleigh`: 64 valores de 3 a 1.000 direções, contra o `mpmath` com 34 dígitos e o SciPy.
  Com 60.000 amostras aleatórias de 3 a 200 valores, os alarmes falsos são os que ele promete.
- A média, o desvio, a concentração e κ: 300 amostras aleatórias contra o SciPy, com 11
  dígitos iguais ou mais.
- Girar todos os valores gira a média e não muda o resto. Adicioná-los em partes dá o mesmo
  resultado.

## Versão mínima de Rust suportada

Rust 1.88. O crate não tem dependências.

## Como contribuir

Relatos de bugs, ideias e pull requests são bem-vindos. Leia primeiro o
[CONTRIBUTING.md](../CONTRIBUTING.md) e use as
[Discussions](https://github.com/fernandodilland/circstat/discussions) para
perguntas.

## Licença

O [circstat](https://github.com/fernandodilland/circstat) é distribuído
sob a [licença MIT](../LICENSE).
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).
