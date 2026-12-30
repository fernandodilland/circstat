# circstat

[English](../README.md) · [Español](README.es.md) · [Português](README.pt-BR.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · **日本語** · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/circstat?style=social&logo=rust)](https://crates.io/crates/circstat)
[![crates.io downloads](https://img.shields.io/crates/d/circstat?style=social&logo=rust)](https://crates.io/crates/circstat)
[![docs.rs](https://img.shields.io/docsrs/circstat?style=social&logo=docsdotrs)](https://docs.rs/circstat)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/circstat/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/circstat/actions/workflows/ci.yml)

角度や時刻など、一巡すると最初に戻る値の統計です。平均と偏差に加え、値が本当に集中しているのか、偶然なのかがわかります。

Philipp Berens による MATLAB 用ツールボックス [CircStat](https://github.com/circstat/circstat-matlab) の、主な関数の独立した実装です。

```rust
use circstat::Circular;

let logins = Circular::hours().with([22.4, 23.1, 0.3, 1.8, 23.7, 21.9, 0.9, 23.5, 2.2, 22.8]);

logins.mean();     // Some(23.85), 23:51
logins.margin95(); // Some(0.87), 52 minutes
logins.std_dev();  // 1.4 hours
logins.rayleigh(); // 0.000002
```

この時刻を普通に平均すると 14:16 になりますが、その時間には誰もサインインしておらず、しかも誤りだと知らせるものは何もありません。風向き、方位、位相、色、曜日、分子の角度でも同じことが起こります。

## 使い方

```sh
cargo add circstat
```

- まず `Circular::hours()`、`degrees()`、`radians()` を使います。それ以外の周期には `new(period)` を使います（曜日なら 7）。次に `with` や `add` で値を追加します。時刻ごとの件数しかない場合は `add_many` を使います。
- 保持するのはいくつかの和だけなので、際限なく数え続けられます。`merge` は、複数のスレッドやサーバーが持つ結果をまとめます。
- 0° と 180° の場合のように方向がないとき、`mean` は丸め誤差から生じた角度ではなく `None` を返します。
- `rayleigh` は、どの時刻も同じ確率だと仮定した場合に、これほどの集中が現れる確率です。
- `difference(350.0, 10.0, 360.0)` は 20 です。一方の角度からもう一方へ、短いほうを回った値です。

各関数に対応する CircStat の関数名は、ドキュメントに記載しています。

## レイリー検定に通常の公式を使わない理由

通常の公式は近似であり、値が少ないと誤ります。値が 8 個で集中度が 0.9 の場合、確率は 0.00021 ですが、CircStat の公式では 0.00035 になります。値が 20 個で集中度が 0.97 の場合は、実際の 900 倍を超えます。このクレートの誤差は次のとおりです。

| 値の数 | 誤差 |
|---|---|
| 5 から 99 | 0.01 % 未満。確率が 0.0000001 より小さい場合は 2 % |
| 100 以上 | 0.03 % 未満 |
| 3 と 4 | 1 % 未満。確率が 0.001 より小さい場合は 3 % |

計算には 0.6 µs から 0.5 ms かかります。値の追加は 60 ns です。

## 使う前に

- この検定が見るのは、ピークが一つの場合だけです。6:00 と 18:00 のサインインが同じ数だと、集中はないと判定します。向かい合う二つのピークを調べるには、周期の半分を使ってください。時刻なら `new(12.0)` です。
- `margin95` には 25 個ほどの値が必要です。シミュレーションで実際の平均が範囲内に入った割合は、25 個で 93 から 94 %、10 個で 90 から 92 %、5 個で 85 から 89 % でした。
- `rayleigh` は小数を含む値を想定しています。時単位の整数に丸めた値が少数しかない場合、想定よりも頻繁に、偶然同じ値が現れます。
- 数値でない値があると、結果も数値でなくなるか、`None` になります。
- 中央値、群間の検定、空間内の方向は扱いません。

## テスト方法

- `rayleigh`：3 から 1,000 個の方向からなる 64 件の値を、34 桁の `mpmath` と SciPy の結果と照合しています。3 から 200 個の値を持つ 60,000 個の無作為な標本では、誤報の割合は約束どおりです。
- 平均、偏差、集中度、κ：300 個の無作為な標本で SciPy と比較し、11 桁以上が一致します。
- すべての値を回転させると、平均も同じだけ回転し、それ以外は変わりません。分割して追加しても、結果は同じです。

## サポートする最小の Rust バージョン

Rust 1.88 です。依存クレートはありません。

## コントリビューション

バグ報告、アイデア、プルリクエストを歓迎します。まず [CONTRIBUTING.md](../CONTRIBUTING.md) をお読みください。質問には [Discussions](https://github.com/fernandodilland/circstat/discussions) をご利用ください。

## ライセンス

[circstat](https://github.com/fernandodilland/circstat) は [MIT ライセンス](../LICENSE)の下で公開されています。Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).
