# yozakura-terminal

[English](README.md) | [日本語](README.ja.md)

[![CI](https://github.com/tunapeanuts/yozakura-terminal/actions/workflows/ci.yml/badge.svg)](https://github.com/tunapeanuts/yozakura-terminal/actions/workflows/ci.yml)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue)](#ライセンス)
[![Rust 1.88+](https://img.shields.io/badge/rust-1.88%2B-orange)](https://www.rust-lang.org)

夜桜をターミナルに咲かせる。

![夜のお堀に咲く桜と、両岸に並ぶ屋台、遠くでオレンジに光る東京タワー](docs/images/yozakura.gif)

ターミナルに動く場面を描くための道具です。
どれも [ratatui](https://ratatui.rs) のウィジェットとして使えます。
場面は画像や素材を使わず、形の計算だけで描きます。
画素ごとに、手前から順に「そこに何が立っているか」を調べて色を決め、時計を進めると場面が動きます。
雲は流れ、水面はきらめき、花びらは舞いますが、点滅するものはありません。

## 自分で描く

```toml
[dependencies]
yozakura-terminal = { version = "0.1", default-features = false }
```

ターミナルのセルは縦が横のおよそ 2 倍なので、1 つのセルに正方形の画素を上下に 2 つ置けます。
`Pixels` はこの 2 つを `▀` で描きます。
文字の色が上の画素、背景の色が下の画素です。
そのため、24 ビットカラーを表示できるターミナルが必要です。
場面は、画素ごとに色を返す関数として書きます：

```rust
use ratatui::Frame;
use yozakura_terminal::{
    Pixels,
    color::{mix, rgb},
    noise::{noise, noise2},
    shape::smoothstep,
};

/// A moon over a dark ridge, with thin cloud drifting past.
fn night(width: u16, rows: u16, seconds: f64) -> Pixels {
    let (wide, high) = (f64::from(width), f64::from(rows));
    let moon = (0.7 * wide, 0.3 * high);
    Pixels::from_fn(width, rows, |x, row| {
        let (x, y) = (f64::from(x) + 0.5, f64::from(row) + 0.5);
        // Nearest first: the ridge, then the moon, then the sky.
        if y > high * (0.6 + 0.15 * noise(x / 16.0, 1)) {
            return rgb(12, 12, 24);
        }
        let distance = (x - moon.0).hypot(y - moon.1);
        if distance < 4.0 {
            return rgb(246, 238, 212);
        }
        let sky = mix(rgb(10, 12, 40), rgb(70, 52, 96), (y / high) as f32);
        let glow = 1.0 - smoothstep(4.0, 30.0, distance);
        let cloud = smoothstep(0.6, 0.8, noise2(x / 14.0 + seconds * 0.05, y / 3.0, 2));
        mix(sky, rgb(200, 190, 214), (0.5 * glow + 0.3 * cloud) as f32)
    })
}

fn draw(frame: &mut Frame, seconds: f64) {
    let area = frame.area();
    frame.render_widget(night(area.width, 2 * area.height, seconds), area);
}
```

| 道具 | |
| --- | --- |
| `Pixels` | 1 つのセルに 2 つずつ置く正方形の画素 |
| `Braille` | 1 つのセルに 8 つずつ置く点字の点で描く細い線。文字の背後に置く |
| `color` | 色を作る `rgb`、空や霞や光を作る `mix`、描いたものを別の色の組に移す `recolor` |
| `noise` | `hash`、`noise`、`noise2`。乱数のように見えて毎回同じ値になるので、画面がちらつかない |
| `shape` | 輪郭をぼかす `smoothstep`、稜線や屋根の線を引く `profile` |

<p align="center"><img src="docs/images/moonlit-bay.png" alt="月の下の入り江。岬の村に灯りがともり、水面に月の道が映る"></p>

[`examples/moonlit-bay.rs`](examples/moonlit-bay.rs) は、この道具だけで 1 つの場面を描いた例です（`cargo run --example moonlit-bay` で動きます）。
どの大きさでも崩れない構図の決め方から、1 フレームを軽く保つ工夫までは、[場面の描き方](docs/techniques.ja.md) にまとめました。

## 場面

この道具で何が描けるかの見本として、7 つの場面を収めています。

<table>
  <tr>
    <td width="50%" align="center"><img src="docs/images/mont-saint-michel.png" alt="夕暮れの静かな湾の向こうのモン・サン＝ミシェル"><br><code>mont-saint-michel</code>：夕暮れの湾の向こうのモン・サン＝ミシェル</td>
    <td width="50%" align="center"><img src="docs/images/edinburgh.png" alt="日没直後、町の屋根の向こうの岩山でライトアップされたエディンバラ城"><br><code>edinburgh</code>：日没直後、町の屋根の向こうの城</td>
  </tr>
  <tr>
    <td width="50%" align="center"><img src="docs/images/venice.png" alt="突き当たりにサルーテ聖堂のドームが見えるベネチアの大運河"><br><code>venice</code>：薄雲の下の大運河</td>
    <td width="50%" align="center"><img src="docs/images/dubrovnik.png" alt="丘の上から見下ろしたドゥブロヴニクの旧市街と港"><br><code>dubrovnik</code>：夏の午後の旧市街と港</td>
  </tr>
  <tr>
    <td width="50%" align="center"><img src="docs/images/midnight-tokyo.png" alt="高い所から見た、真夜中の街の灯りの中でオレンジに光る東京タワー"><br><code>midnight-tokyo</code>：真夜中の東京タワーと街</td>
    <td width="50%" align="center"><img src="docs/images/mount-fuji.png" alt="満開の桜の向こうの雪をかぶった富士山と、右手の五重塔"><br><code>mount-fuji</code>：春の朝、桜の向こうの富士山</td>
  </tr>
  <tr>
    <td width="50%" align="center"><img src="docs/images/yozakura.png" alt="夜のお堀に咲く桜と、遠くの東京タワー"><br><code>yozakura</code>：東京のお堀の夜桜</td>
    <td width="50%"></td>
  </tr>
</table>

自分で描いた場面を、ここに加えることもできます。
置き場所は [場面を加える](docs/techniques.ja.md#場面を加える) に書きました。

### 眺める

`yozakura` コマンドで、場面を全画面に表示できます。

```sh
cargo install yozakura-terminal
```

[cargo-binstall](https://github.com/cargo-bins/cargo-binstall) を使うと、コンパイルせずにビルド済みのバイナリを取得できます（`cargo binstall yozakura-terminal`）。
Rust がない場合は、[Releases](https://github.com/tunapeanuts/yozakura-terminal/releases) から Linux、macOS、Windows 向けのアーカイブをダウンロードして展開し、`yozakura` を `PATH` の通った場所に置いてください。

```sh
yozakura              # 夜桜
yozakura edinburgh    # 名前で場面を選ぶ
yozakura --cycle 60   # 1 分ごとに次の場面へ
yozakura --list       # 場面の一覧
```

| キー | |
| --- | --- |
| `→` `l` `n` / `←` `h` `p` | 次の場面、前の場面 |
| `1` から `7` | 番号で場面を選ぶ |
| `s` | カラーと淡い線画を切り替える |
| `Space` | 場面を止める、また動かす |
| `i` | 説明の帯を表示する、隠す |
| `q` `Esc` `Ctrl+C` | 終了 |

`--sketch` を付けると淡い線画で始まり、`--still` を付けると止まった状態で始まります。
すべてのオプションは `yozakura --help` で確認できます。
線画（スケッチ）には点字の文字を含むフォントが必要です。

### アプリに組み込む

`Panorama` は領域全体に場面を描きます。
時計（秒）を実際の時間に合わせて進めると、場面が動きます。

```rust
use ratatui::Frame;
use yozakura_terminal::{Panorama, Scene};

fn draw(frame: &mut Frame, seconds: f64) {
    let view = Panorama::new(Scene::Edinburgh).clock(seconds);
    frame.render_widget(view, frame.area());
}
```

各場面は水平線（horizon）を基準に構図を決めています。
既定では、水平線は上から 3 分の 1 の位置です。
見どころは上から `horizon × 17 / 11` 行より上にあり、それより下は水面、屋根、地面なので、一覧やダイアログで覆っても構いません。
`.horizon(rows)` で自分の画面構成に合わせられます。
[`examples/behind-a-list.rs`](examples/behind-a-list.rs) は、この方法で手前に一覧を重ねる例です（`cargo run --example behind-a-list` で動きます）。

`Sketch` は同じ名所のいくつかを淡い点字の線で描きます。
場面ごとの暗い地の色 `Scene::ground()` の上で、文字の背後に置くためのものです。
点のあるセルだけを描き、ほかのセルには手を触れません。

```rust
use ratatui::{Frame, style::Style};
use yozakura_terminal::{Scene, Sketch};

fn draw(frame: &mut Frame, seconds: f64) {
    let area = frame.area();
    frame.buffer_mut().set_style(area, Style::new().bg(Scene::Venice.ground()));
    frame.render_widget(Sketch::new(Scene::Venice).clock(seconds), area);
    // ... この上に文字を描く
}
```

`Panorama` のうち動かない部分は、画面の大きさごとに一度だけ計算して保持します。
そのため 2 フレーム目以降は、1 フレームあたり 1 から 2 ミリ秒ほどで描けます。
動きを滑らかに見せるには、45 ミリ秒ごとくらいに描き直してください。

## 場面の由来

これらの場面は、ターミナル向け Markdown エディタ [notrium](https://github.com/tunapeanuts/notrium) の背景として描いたものです。
ここにある道具は、その場面から取り出しました。

## ライセンス

[Apache License, Version 2.0](LICENSE-APACHE) または [MIT license](LICENSE-MIT) のいずれかを選んで利用できます。

特に明示しない限り、このクレートに含めるために意図的に提出された貢献は、Apache-2.0 ライセンスの定義に従い、追加の条件なしに上記のデュアルライセンスで提供されるものとします。
