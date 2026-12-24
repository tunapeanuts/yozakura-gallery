# yozakura-gallery

[English](README.md) | [日本語](README.ja.md)

[![CI](https://github.com/tunapeanuts/yozakura-gallery/actions/workflows/ci.yml/badge.svg)](https://github.com/tunapeanuts/yozakura-gallery/actions/workflows/ci.yml)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue)](#ライセンス)
[![Rust 1.88+](https://img.shields.io/badge/rust-1.88%2B-orange)](https://www.rust-lang.org)

ターミナルに描く景色を集めた、テーマのギャラリーです。
ここにあるテーマはすべて [ギャラリーのページ](https://tunapeanuts.github.io/yozakura-gallery/) でも見られ、新しいテーマが加わるとページにも並びます。

![ターミナルで動く yozakura-gallery アプリ。プロンプトで yozakura-gallery と打つと、真夜中の東京タワーと街の灯りを背にギャラリーが開く。一覧をエディンバラ、ドゥブロヴニクと上がり、night で検索すると 3 つに絞られる。moonlit-bay を全画面にすると月夜の入り江が映り、→ キーで東京の夜桜に移る。q でギャラリーに戻り、b で夜桜を背景にして、もう一度 q でプロンプトに戻る](docs/images/gallery.gif)

どの景色も画像や素材を使わず、形の計算だけで描いています。
このリポジトリには次の 3 つが入っています。

- **テーマ**：夕暮れのモン・サン＝ミシェルから東京の夜桜まで、端末いっぱいに景色を描きます。
  1 つのテーマが [`themes/`](themes/) の 1 つの Rust ファイルになっていて、どれも [notrium](https://github.com/tunapeanuts/notrium) のテーマとして使えます。
- **アプリ** `yozakura-gallery`：テーマを名前、描いたもの、タグで探し、全画面で眺められます。
  一覧の背景には、そのうちの 1 つがランダムに映ります。
- **道具**：自分でテーマを描くための [ratatui](https://ratatui.rs) のウィジェットで、[テーマの作り方](docs/making-themes.ja.md) の手引きも付いています。

## アプリ

```sh
cargo install yozakura-gallery
```

[cargo-binstall](https://github.com/cargo-bins/cargo-binstall) を使うと、コンパイルせずにビルド済みのバイナリを取得できます（`cargo binstall yozakura-gallery`）。
Rust がない場合は、[Releases](https://github.com/tunapeanuts/yozakura-gallery/releases) から Linux、macOS、Windows 向けのアーカイブをダウンロードして展開し、中の `yozakura-gallery` を `PATH` の通った場所に置いてください。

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

全画面表示は `--sketch` を付けると淡い線画で、`--still` を付けると止まった状態で始まります。
`--png FILE` を付けた場合は、全画面にする代わりにその絵を PNG として FILE に書き出します。
このほかのオプションは `yozakura-gallery --help` で確認できます。

表示には 24 ビットカラーに対応したターミナルが必要で、淡い線画には点字の文字を含むフォントも必要です。

## テーマ

[ギャラリーのページ](https://tunapeanuts.github.io/yozakura-gallery/) には、すべてのテーマが説明とタグ付きで並んでいます。
そのうち、下の 8 つは notrium にはじめから入っているテーマです。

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
    <td width="50%" align="center"><img src="docs/images/kiyomizu.png" alt="ライトアップされた夜の清水の本堂と舞台。下に赤と橙の紅葉、左に金色のもみじ、遠くに街の灯り"><br><code>kiyomizu</code>：紅葉の夜の清水の舞台</td>
  </tr>
</table>

notrium はビルドのときにこの 8 つのファイルを取り込むので、テーマのフォルダーに何も置かなくても使えます。
たとえば `notrium --theme mount-fuji` とすれば富士山のテーマで起動します。

ほかのテーマは `notrium --add-theme` で取り込めます。
たとえば、下の [ライブラリで描く](#ライブラリで描く) で例にしている [`moonlit-bay`](themes/moonlit-bay.rs)（月の下の入り江）なら `notrium --add-theme moonlit-bay` を実行します。
すると notrium がそのファイルを `~/.config/notrium/themes/` に置いてビルドし、以後は `t` か `Ctrl+T` で切り替えていくと、入っているテーマの後に出てきます。
初回のビルドには 1 分ほどかかることがあります。
名前を付けずに `notrium --add-theme` だけを実行すると、取り込めるテーマの一覧が出ます。

自分のテーマは、画素ごとの色を返す関数を書いた Rust ファイル 1 つで作れます。
基本の型からうまく描くコツ、アプリでの確かめ方までを [テーマの作り方](docs/making-themes.ja.md) にまとめました。
できたテーマをギャラリーに加えるときは、`themes/` にファイルを加えるプルリクエストを開いてください。

<details>
<summary>notrium を使う人へ：Graph の ui</summary>

[`ui/`](ui/) のファイルは notrium の Graph（Vault を町として見せる画面）を描きます。
[`european.rs`](ui/european.rs) は石造りのゴシック、バロック、ロマネスクの建物を、[`japanese.rs`](ui/japanese.rs) は大きな屋根の城、広間、家を描きます。
どちらも notrium に入っていて、ふだんはテーマが `ARCHITECTURE` で指定した ui が使われます。
別の ui にしたいときは、Graph で `u` を押すか、`notrium --ui japanese` のように起動します。

自分の ui は `~/.config/notrium/ui/` にファイルを置けば使えます。
notrium がテーマと同じようにビルドし、`u` で切り替えていくと、入っている 2 つの後に出てきます。
ここにある ui のうち notrium に入っていないものは `notrium --add-ui NAME` で取り込めます。
ファイルに何を書き、どう確かめるかは [ui の作り方](docs/making-ui.ja.md) にあります。

アプリでも ui を見られます。
`Tab` でテーマの一覧から ui の一覧に移れ、`yozakura-gallery --in ui` で起動すればはじめから ui の一覧が開きます。
それぞれの ui は、建物を近くから見た正面図と町の地図で示されます。

</details>

## ライブラリで描く

次の 3 つの決まりに沿って描けば、山でも街でも海でも、ここにあるテーマと同じ落ち着いた見え方になります。

1. **画素ごとに、手前から順に「ここに何があるか」を調べる。**
   たとえば稜線、月、空の順に調べ、最初に当たったものをその画素の色にします。
2. **動きはすべて 1 つの時計で決める。**
   雲の位置も水面の揺れも時計から計算するので、時計を止めれば絵も止まります。
   また、ゆっくり流れたりきらめいたりはしても、点滅はさせません。
3. **乱数の代わりに `hash` を使う。**
   どの窓に灯りがともり、どこに星があるかが毎フレーム同じになるので、画面がちらつきません。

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

この画素はターミナルの 1 つのセルに上下 2 つずつ入り、それぞれが別の色を持ちます。
そのため、24 ビットカラーを表示できるターミナルが必要です。

| 道具 | |
| --- | --- |
| `Pixels` | 1 つのセルに 2 つずつ置く正方形の画素 |
| `Braille` | 1 つのセルに 8 つずつ置く点字の点で描く細い線。文字の背後に置く |
| `color` | 色を作る `rgb`、空や霞や光を作る `mix`、描いたものを別の色の組に移す `recolor` |
| `noise` | `hash`、`noise`、`noise2`。乱数のように見えて毎回同じ値になるので、画面がちらつかない |
| `shape` | 輪郭をぼかす `smoothstep`、稜線や屋根の線を引く `profile` |

<p align="center"><img src="docs/images/moonlit-bay.png" alt="月の下の入り江。岬の村に灯りがともり、水面に月の道が映る"></p>

もっと大きな例として、これらの道具だけで月の下の入り江を描いた [`themes/moonlit-bay.rs`](themes/moonlit-bay.rs) があります。
どの大きさでも崩れない構図の決め方や 1 フレームを軽く保つ工夫は [テーマの描き方](docs/techniques.ja.md) にまとめました。

### テーマを自分のアプリに組み込む

テーマのファイルはふつうの Rust のモジュールなので、自分のアプリでも使えます。
ファイルをアプリにコピーして `#[path]` で取り込み、時計（秒）を渡して `panorama` を描いてください。
必要なのは `ratatui` とこのクレートだけです。

```rust
use ratatui::Frame;

#[allow(dead_code)] // notrium とギャラリーだけが読む項目
#[path = "themes/edinburgh.rs"]
mod edinburgh;

fn draw(frame: &mut Frame, seconds: f64) {
    let area = frame.area();
    let horizon = area.height / 3;
    // 画素は 1 つのセルに 2 つなので、行数も水平線の位置も 2 倍にして渡す。
    let view = edinburgh::panorama(area.width, 2 * area.height, 2 * horizon, seconds);
    frame.render_widget(view, area);
}
```

時計の値が同じなら、いつも同じ絵が描かれます。
また、エディンバラの時計塔は時計の値を 0 時からの秒数として読み、その時刻を指します。

各テーマは水平線（horizon）を基準に構図を決めています。
見どころは上から `horizon × 17 / 11` 行より上に収まり、それより下は水面、屋根、地面なので、一覧やダイアログで覆っても構いません。
実際に一覧を手前に重ねた例が [`examples/behind-a-list.rs`](examples/behind-a-list.rs) にあります（`cargo run --example behind-a-list` で動きます）。

パノラマのほかに、テーマの `page` は同じ名所のいくつかを淡い点字の線で描きます。
これはテーマの暗い地の色 `PALETTE[1]` の上で文字の背後に置くためのもので、点のあるセルだけを描き、ほかのセルには手を触れません。

```rust
use ratatui::{Frame, style::Style};

#[allow(dead_code)]
#[path = "themes/venice.rs"]
mod venice;

fn draw(frame: &mut Frame, seconds: f64) {
    let area = frame.area();
    frame.buffer_mut().set_style(area, Style::new().bg(venice::PALETTE[1]));
    frame.render_widget(venice::page(area.width, area.height, seconds), area);
    // ... この上に文字を描く
}
```

パノラマのうち動かない部分は画面の大きさごとに一度だけ計算して保持するので、2 フレーム目以降は 1 フレームあたり 1 から 2 ミリ秒ほどで描けます。
動きを滑らかに見せるには、45 ミリ秒ごとくらいに描き直してください。

## テーマの由来

名所のテーマは、もともとターミナル向け Markdown エディタ [notrium](https://github.com/tunapeanuts/notrium) の背景として描いたもので、ここにある道具もそのテーマから取り出しました。

## ライセンス

[Apache License, Version 2.0](LICENSE-APACHE) または [MIT license](LICENSE-MIT) のいずれかを選んで利用できます。

特に明示しない限り、このクレートに含めるために意図的に提出された貢献は、Apache-2.0 ライセンスの定義に従い、追加の条件なしに上記のデュアルライセンスで提供されるものとします。

ギャラリーのページで使うフォント（`site/fonts/` の [Fira Code](https://github.com/tonsky/FiraCode)）はクレートに含まれず、[SIL Open Font License 1.1](site/fonts/OFL.txt) で配布されています。
