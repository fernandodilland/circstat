# circstat

[English](../README.md) · [Español](README.es.md) · [Português](README.pt-BR.md) · **Français** · [Deutsch](README.de.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/circstat?style=social&logo=rust)](https://crates.io/crates/circstat)
[![crates.io downloads](https://img.shields.io/crates/d/circstat?style=social&logo=rust)](https://crates.io/crates/circstat)
[![docs.rs](https://img.shields.io/docsrs/circstat?style=social&logo=docsdotrs)](https://docs.rs/circstat)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/circstat/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/circstat/actions/workflows/ci.yml)

Des statistiques sur les angles, les heures de la journée et tout ce qui recommence : la moyenne,
l'écart type, et si les valeurs se concentrent réellement ou si c'est le hasard.

C'est une implémentation indépendante des principales fonctions de
[CircStat](https://github.com/circstat/circstat-matlab), la toolbox de Philipp Berens pour
MATLAB.

```rust
use circstat::Circular;

let logins = Circular::hours().with([22.4, 23.1, 0.3, 1.8, 23.7, 21.9, 0.9, 23.5, 2.2, 22.8]);

logins.mean();     // Some(23.85), 23:51
logins.margin95(); // Some(0.87), 52 minutes
logins.std_dev();  // 1.4 hours
logins.rayleigh(); // 0.000002
```

La moyenne habituelle de ces heures est 14:16, quand personne ne se connecte, et rien ne signale
qu'elle est fausse. Il en va de même avec le vent, les boussoles, les phases, les couleurs, les
jours de la semaine ou les angles de molécules.

## Utilisation

```sh
cargo add circstat
```

- Commencez avec `Circular::hours()`, `degrees()`, `radians()`, ou `new(period)` pour toute autre
  période, comme 7 pour les jours de la semaine. Utilisez ensuite `with`, `add`, ou `add_many`
  s'il n'y a qu'un effectif pour chaque heure.
- Il ne conserve que quelques sommes, et peut donc compter sans fin. `merge` réunit ce que
  détiennent plusieurs threads ou serveurs.
- `mean` renvoie `None` s'il n'y a pas de direction, comme avec 0° et 180°, et non un angle issu
  de l'arrondi.
- `rayleigh` est la probabilité d'observer cette concentration si toutes les heures étaient
  également probables.
- `difference(350.0, 10.0, 360.0)` vaut 20 : d'un angle à l'autre par le côté le plus court.

La documentation donne le nom de chaque fonction dans CircStat.

## Le test de Rayleigh n'utilise pas la formule habituelle

Les formules habituelles sont des approximations, et elles se trompent avec peu de valeurs. Avec
8 valeurs et une concentration de 0,9, la probabilité est de 0,00021, et la formule de CircStat
donne 0,00035. Avec 20 valeurs et 0,97, elle donne plus de 900 fois la valeur réelle. Ici :

| Valeurs | Erreur |
|---|---|
| 5 à 99 | moins de 0,01 %, ou 2 % si la probabilité est inférieure à 0,0000001 |
| 100 ou plus | moins de 0,03 % |
| 3 et 4 | moins de 1 %, ou 3 % si la probabilité est inférieure à 0,001 |

Il prend de 0,6 µs à 0,5 ms. Ajouter une valeur prend 60 ns.

## Avant de l'utiliser

- Le test ne voit qu'un seul pic. Avec autant de connexions à 6:00 qu'à 18:00, il indique qu'il
  n'y a pas de concentration. Pour chercher deux pics opposés, utilisez la moitié de la période :
  `new(12.0)` pour des heures.
- `margin95` a besoin d'environ 25 valeurs. Dans des simulations, la moyenne réelle était à
  l'intérieur 93 à 94 % du temps avec 25, 90 à 92 % avec 10, et 85 à 89 % avec 5.
- `rayleigh` attend des valeurs avec des décimales. Si elles sont arrondies à l'heure entière et
  peu nombreuses, elles se répètent par hasard plus qu'il ne le prévoit.
- Si une valeur n'est pas un nombre, les résultats n'en sont pas non plus, ou valent `None`.
- Il ne propose ni la médiane, ni les tests entre groupes, ni les directions dans l'espace.

## Comment il est testé

- `rayleigh` : 64 valeurs de 3 à 1 000 directions, face à `mpmath` avec 34 chiffres et à SciPy.
  Avec 60 000 échantillons aléatoires de 3 à 200 valeurs, les fausses alarmes sont celles qu'il
  promet.
- La moyenne, l'écart type, la concentration et κ : 300 échantillons aléatoires face à SciPy,
  avec 11 chiffres identiques ou plus.
- Faire tourner toutes les valeurs fait tourner la moyenne et ne change pas le reste. Les ajouter
  par parties donne le même résultat.

## Version minimale de Rust prise en charge

Rust 1.88. Le crate n'a aucune dépendance.

## Contribuer

Les signalements de bugs, les idées et les pull requests sont les bienvenus.
Lisez d'abord [CONTRIBUTING.md](../CONTRIBUTING.md), et utilisez les
[Discussions](https://github.com/fernandodilland/circstat/discussions) pour
vos questions.

## Licence

[circstat](https://github.com/fernandodilland/circstat) est distribué
sous la [licence MIT](../LICENSE).
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).
