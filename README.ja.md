# yozakura-gallery

[English](README.md) | [日本語](README.ja.md)

[![CI](https://github.com/tunapeanuts/yozakura-gallery/actions/workflows/ci.yml/badge.svg)](https://github.com/tunapeanuts/yozakura-gallery/actions/workflows/ci.yml)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue)](#ライセンス)
[![Rust 1.88+](https://img.shields.io/badge/rust-1.88%2B-orange)](https://www.rust-lang.org)

ターミナルで動く場面とテーマのギャラリーです。

![ターミナルで動く yozakura-gallery アプリ。プロンプトで yozakura-gallery と打つと、真夜中の東京タワーと街の灯りを背にギャラリーが開く。一覧をドゥブロヴニク、ヴェネツィアと上がり、night で検索すると 3 つに絞られる。テーマ moonlit-bay を全画面にすると月夜の入り江が映り、← キーで東京の夜桜に移る。q でギャラリーに戻り、b で夜桜を背景にして、もう一度 q でプロンプトに戻る](docs/images/gallery.gif)

ここにあるものは、どれも画像や素材を使わず、形の計算だけで描いています。

- **テーマ**：[`themes/`](themes/) に 1 つずつ置いた Rust ファイルです。端末いっぱいに場面を描き、[notrium](https://github.com/tunapeanuts/notrium) のテーマとしても使えます。
- **場面**：ライブラリに 7 つ組み込んであります。夕暮れのモン・サン＝ミシェルから東京の夜桜まであります。
- **アプリ** `yozakura-gallery`：テーマと場面を、名前、描いたもの、タグで探し、全画面で眺められます。一覧の背景には、そのうちの 1 つがランダムに映ります。
- **道具**：場面を描くための [ratatui](https://ratatui.rs) のウィジェットと、[テーマの作り方](docs/making-themes.ja.md) の手引きです。

notrium の Graph のデザインも、今後 [`ui/`](ui/) に集めていきます。

## アプリ

```sh
cargo install yozakura-gallery
```

[cargo-binstall](https://github.com/cargo-bins/cargo-binstall) を使うと、コンパイルせずにビルド済みのバイナリを取得できます（`cargo binstall yozakura-gallery`）。
Rust がない場合は、[Releases](https://github.com/tunapeanuts/yozakura-gallery/releases) から Linux、macOS、Windows 向けのアーカイブをダウンロードして展開し、`yozakura-gallery` を `PATH` の通った場所に置いてください。

```sh
yozakura-gallery                   # ギャラリー
yozakura-gallery moonlit-bay       # 1 つを全画面で
yozakura-gallery --cycle 60        # 全画面で、1 分ごとに次へ
yozakura-gallery --search night    # 当てはまるものの一覧
yozakura-gallery --list            # すべての一覧とタグ
```

ギャラリーでのキー：

| キー | |
| --- | --- |
| `↑` `↓` `k` `j` | 選ぶ |
| `/` | 名前、描いたもの、`#タグ` で探す |
| `Enter` | 全画面で眺める |
| `b` | 選んだものを一覧の背景にする |
| `r` | 背景をランダムに別のものにする |
| `q` `Esc` `Ctrl+C` | 終了 |

全画面でのキー：

| キー | |
| --- | --- |
| `→` `l` `n` / `←` `h` `p` | 次、前 |
| `1` から `9` | 番号で選ぶ |
| `s` | カラーと淡い線画を切り替える |
| `Space` | 止める、また動かす |
| `i` | 説明の帯を表示する、隠す |
| `q` `Esc` | ギャラリーに戻る |

`--sketch` を付けると淡い線画で、`--still` を付けると止まった状態で全画面表示が始まります。
すべてのオプションは `yozakura-gallery --help` で確認できます。
24 ビットカラーを表示できるターミナルが必要で、淡い線画には点字の文字を含むフォントも必要です。

## テーマ

<p align="center"><img src="docs/images/moonlit-bay.png" alt="月の下の入り江。岬の村に灯りがともり、水面に月の道が映る"></p>

| テーマ | |
| --- | --- |
| [`moonlit-bay`](themes/moonlit-bay.rs) | 月の下の入り江と、岬の村 |

notrium でテーマを使うときは、そのファイルを `~/.config/notrium/themes/` に置いて notrium を起動します。
初回はビルドに 1 分ほどかかることがあります。
その後は、`t` か `Ctrl+T` で notrium に入っているテーマを順に切り替えた先に、このテーマが来ます。

自分のテーマは、画素ごとの色を返す関数を書いた Rust ファイル 1 つで作れます。
基本の型、うまく描くコツ、アプリでの確かめ方は [テーマの作り方](docs/making-themes.ja.md) にまとめました。
ギャラリーに加えるときは、`themes/` にファイルを加えるプルリクエストを開いてください。

## 場面

道具で何が描けるかの見本として、ライブラリに 7 つの場面を組み込んであります。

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

## ライブラリで描く

ここにある場面と同じ描き方に沿えば、山でも街でも海でも、好きな景色を同じ落ち着いた見え方で描けます。
決まりは 3 つです。

1. **画素ごとに、手前から順に「ここに何があるか」を調べる。**
   画素は稜線、月、空の順に尋ね、最初に当たったものの色になります。
2. **動きはすべて 1 つの時計で決める。**
   雲の位置も水面の揺れも時計から計算するので、時計を止めれば場面も止まります。
   ゆっくり流れたりきらめいたりはしても、点滅はさせません。
3. **乱数の代わりに `hash` を使う。**
   どの窓に灯りがともるか、星がどこにあるかが毎フレーム同じになるので、画面がちらつきません。

```toml
[dependencies]
yozakura-gallery = { version = "0.1", default-features = false }
```

```rust
use ratatui::Frame;
use yozakura_gallery::{
    Pixels,
    color::{mix, rgb},
    noise::{hash, noise, noise2},
    shape::smoothstep,
};

/// 暗い稜線の上の月と星、流れる薄雲。
fn night(width: u16, rows: u16, seconds: f64) -> Pixels {
    let (wide, high) = (f64::from(width), f64::from(rows));
    let moon = (0.7 * wide, 0.3 * high);
    Pixels::from_fn(width, rows, |x, row| {
        let (x, y) = (f64::from(x) + 0.5, f64::from(row) + 0.5);
        // 1. 手前から順に：稜線、月、空。
        if y > high * (0.6 + 0.15 * noise(x / 16.0, 1)) {
            return rgb(12, 12, 24);
        }
        let distance = (x - moon.0).hypot(y - moon.1);
        if distance < 4.0 {
            return rgb(246, 238, 212);
        }
        // 2. 時計で雲を動かす。
        let cloud = smoothstep(0.6, 0.8, noise2(x / 14.0 + seconds * 0.05, y / 3.0, 2));
        // 3. 雲のないところに、毎フレーム同じ星。
        let star = hash(x as i64, y as i64, 3) < 0.005 && cloud == 0.0;
        let sky = mix(rgb(10, 12, 40), rgb(70, 52, 96), (y / high) as f32);
        let sky = if star { rgb(214, 214, 236) } else { sky };
        let glow = 1.0 - smoothstep(4.0, 30.0, distance);
        mix(sky, rgb(200, 190, 214), (0.5 * glow + 0.3 * cloud) as f32)
    })
}

fn draw(frame: &mut Frame, seconds: f64) {
    let area = frame.area();
    frame.render_widget(night(area.width, 2 * area.height, seconds), area);
}
```

ターミナルの 1 つのセルには、この画素が上下に 2 つ入ります。
そのため、24 ビットカラーを表示できるターミナルが必要です。

| 道具 | |
| --- | --- |
| `Pixels` | 1 つのセルに 2 つずつ置く正方形の画素 |
| `Braille` | 1 つのセルに 8 つずつ置く点字の点で描く細い線。文字の背後に置く |
| `color` | 色を作る `rgb`、空や霞や光を作る `mix`、描いたものを別の色の組に移す `recolor` |
| `noise` | `hash`、`noise`、`noise2`。乱数のように見えて毎回同じ値になるので、画面がちらつかない |
| `shape` | 輪郭をぼかす `smoothstep`、稜線や屋根の線を引く `profile` |

どの大きさでも崩れない構図の決め方から、1 フレームを軽く保つ工夫までは、[場面の描き方](docs/techniques.ja.md) にまとめました。

### 場面を自分のアプリに組み込む

`Panorama` は領域全体に場面を描きます。
時計（秒）を実際の時間に合わせて進めると、場面が動きます。
同じ時計の値からは、いつも同じ絵が描かれます。
エディンバラの時計塔は、時計の値を 0 時からの秒数として読み、その時刻を指します。

```rust
use ratatui::Frame;
use yozakura_gallery::{Panorama, Scene};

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
use yozakura_gallery::{Scene, Sketch};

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
