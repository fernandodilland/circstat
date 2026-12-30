# circstat

[English](../README.md) · [Español](README.es.md) · [Português](README.pt-BR.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [日本語](README.ja.md) · **简体中文**

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/circstat?style=social&logo=rust)](https://crates.io/crates/circstat)
[![crates.io downloads](https://img.shields.io/crates/d/circstat?style=social&logo=rust)](https://crates.io/crates/circstat)
[![docs.rs](https://img.shields.io/docsrs/circstat?style=social&logo=docsdotrs)](https://docs.rs/circstat)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/circstat/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/circstat/actions/workflows/ci.yml)

对角度、一天中的时刻以及一切周而复始的量做统计：均值、离散程度，以及这些值是真的集中，还是纯属偶然。

这是 [CircStat](https://github.com/circstat/circstat-matlab)（Philipp Berens 的 MATLAB 工具箱）主要函数的一个独立实现。

```rust
use circstat::Circular;

let logins = Circular::hours().with([22.4, 23.1, 0.3, 1.8, 23.7, 21.9, 0.9, 23.5, 2.2, 22.8]);

logins.mean();     // Some(23.85), 23:51
logins.margin95(); // Some(0.87), 52 minutes
logins.std_dev();  // 1.4 hours
logins.rayleigh(); // 0.000002
```

这些时刻的普通平均值是 14:16，可那时根本没有人登录，而且没有任何东西提示它是错的。风向、罗盘方位、相位、颜色、星期几或分子中的角度也会遇到同样的问题。

## 用法

```sh
cargo add circstat
```

- 从 `Circular::hours()`、`degrees()`、`radians()` 开始；其他周期用 `new(period)`，例如一周的天数用 7。然后使用 `with` 或 `add`；如果手头只有每个小时的计数，则用 `add_many`。
- 它只保存几个累加和，所以可以无限地累计下去。`merge` 把多个线程或服务器上的数据合并起来。
- 当不存在方向时（例如 0° 和 180°），`mean` 返回 `None`，而不是一个由舍入误差产生的角度。
- `rayleigh` 是在所有时刻等可能的前提下，出现这种集中程度的概率。
- `difference(350.0, 10.0, 360.0)` 等于 20：沿较短的一侧从一个角度走到另一个角度。

文档中标明了每个函数在 CircStat 中对应的名称。

## Rayleigh 检验不使用常见公式

常见的公式是近似值，在数据很少时是错的。当有 8 个值、集中度为 0.9 时，概率是 0.00021，而 CircStat 的公式给出 0.00035。当有 20 个值、集中度为 0.97 时，它给出的结果是真实值的 900 多倍。本库的情况如下：

| 值的个数 | 误差 |
|---|---|
| 5 到 99 | 小于 0.01 %；如果概率低于 0.0000001，则为 2 % |
| 100 个或更多 | 小于 0.03 % |
| 3 和 4 | 小于 1 %；如果概率低于 0.001，则为 3 % |

计算耗时 0.6 µs 到 0.5 ms。添加一个值耗时 60 ns。

## 使用之前

- 该检验只能看出一个峰。如果 6:00 和 18:00 的登录次数一样多，它会说没有集中。要查找两个相对的峰，请使用周期的一半：对小时用 `new(12.0)`。
- `margin95` 需要大约 25 个值。在模拟中，有 25 个值时真实均值落在区间内的比例为 93 到 94 %，10 个值时为 90 到 92 %，5 个值时为 85 到 89 %。
- `rayleigh` 预期数值带有小数。如果它们被舍入为整点且数量很少，偶然重复的情况会比它预期的多。
- 如果某个值不是数字（NaN），结果也不是数字，或者是 `None`。
- 它不提供中位数、组间检验或空间中的方向。

## 它是如何测试的

- `rayleigh`：用 3 到 1,000 个方向的 64 组值，与使用 34 位数字的 `mpmath` 以及 SciPy 对比。在 3 到 200 个值的 60,000 个随机样本中，误报的比例与它承诺的一致。
- 均值、离散程度、集中度和 κ：用 300 个随机样本与 SciPy 对比，有 11 位或更多有效数字相同。
- 把所有值一起旋转，均值随之旋转，其余结果不变。分批添加得到相同的结果。

## 最低支持的 Rust 版本

Rust 1.88。本 crate 没有任何依赖。

## 参与贡献

欢迎提交 bug 报告、想法和 pull request。请先阅读 [CONTRIBUTING.md](../CONTRIBUTING.md)，有问题请到 [Discussions](https://github.com/fernandodilland/circstat/discussions) 提问。

## 许可证

[circstat](https://github.com/fernandodilland/circstat) 基于 [MIT 许可证](../LICENSE)发布。Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland)。
