# テーマの作り方

[English](making-themes.md)

テーマは [`themes/`](../themes/) に置く 1 つの Rust ファイルである。
中身は、[Ratatui](https://ratatui.rs) とこのクレートで描く、端末いっぱいの景色である。
必要なら、[notrium](https://github.com/tunapeanuts/notrium) が使う色、マーク、建物の種類も書ける。
ギャラリーは `themes/` のファイルをすべてアプリに組み込み、notrium は同じファイルをそのまま読み込む。
書き始めるときは、テーマ一式がそろった [`themes/moonlit-bay.rs`](../themes/moonlit-bay.rs) を手本にするとよい。
同じ場所にあるほかのファイルは notrium に入っている名所のテーマで、同じ型でどこまで描けるかを示している。

## 基本の型

次のファイルだけで、テーマとして動く。
夜明けの湖に、霧が流れる景色である。

```rust
//! A lake at dawn under a sky going from blue to gold. Mist drifts over
//! the water, and nothing blinks.

use yozakura_gallery::{
    Pixels,
    color::{mix, rgb},
    noise::noise2,
    shape::smoothstep,
};

/// What the gallery finds it by.
const TAGS: [&str; 3] = ["dawn", "lake", "mist"];

/// The scene: `width` pixels across and `rows` down, its horizon `horizon`
/// pixels down, at `seconds` on the clock.
fn panorama(width: u16, rows: u16, horizon: u16, seconds: f64) -> Pixels {
    let horizon = f64::from(horizon.max(1));
    Pixels::from_fn(width, rows, |x, row| {
        // The middle of the pixel, so that shapes sit evenly on it.
        let (x, y) = (f64::from(x) + 0.5, f64::from(row) + 0.5);
        // Nearest first: the water below the horizon, with mist over it.
        if y > horizon {
            let mist = smoothstep(0.5, 0.8, noise2(x / 20.0 + seconds * 0.03, y / 4.0, 1));
            return mix(rgb(40, 52, 70), rgb(170, 176, 184), (0.4 * mist) as f32);
        }
        // Then the sky, blue at the top and gold at the horizon.
        mix(rgb(70, 90, 140), rgb(240, 190, 140), (y / horizon) as f32)
    })
}
```

`themes/lake-at-dawn.rs` として保存すると、テーマ `lake-at-dawn` になる。
テーマの名前はファイル名から `.rs` を除いたもので、英小文字、数字、ハイフンで書き、そこにあるほかのテーマの名前とは重ならないようにする。
ギャラリーも notrium も Ratatui とこのクレートを用意するので、`Cargo.toml` も `main` もいらない。
`cargo run -- --new lake-at-dawn` を実行すると、この湖のテーマを `themes/lake-at-dawn.rs` に書き出すので、そこから書き始められる。
項目を `pub` にする必要もない。

| 項目 | 役割 | 省いたとき |
| --- | --- | --- |
| `//!` の行 | 何を描いたか。最初の文がギャラリーでの題になる | （必須） |
| `fn panorama(width: u16, rows: u16, horizon: u16, seconds: f64) -> Pixels` | 景色 | （必須） |
| `const TAGS: [&str; N]` | ギャラリーで探すための言葉 | （ギャラリーでは必須） |
| `const AUTHOR: &str` | 作った人の GitHub の名前（`@` なし）。ギャラリーのページに載り、リンクになる | 名前を出さない |
| `fn page(width: u16, height: u16, seconds: f64) -> Braille` | notrium のページの奥に引く淡い線 | 何も引かない |
| `const MARK: [&str; 4]` | notrium のヘッダーで名前の横に出すマーク | 星の下の丘 |
| `const PALETTE: [Color; 13]` | notrium の 13 色の石の色を、それぞれ何色に置き換えるか | 石の色のまま |
| `const ARCHITECTURE: &str` | notrium が Graph を描く [ui](making-ui.ja.md)。[`ui/`](../ui/) にあるファイルの名前で、`"european"` や `"japanese"` など | `"european"` |

ギャラリーでは `s` で `page` を表示でき、テーマを背景にしている間は一覧の枠をそのテーマの `PALETTE` で描く。
`panorama` と `page` は、ほかの Ratatui のウィジェットを返してもよい。
そのときは、そのウィジェットを領域全体に描く。
[`themes/mont-saint-michel.rs`](../themes/mont-saint-michel.rs) がその例である。
notrium がそれぞれをどこで使うかは、notrium の [テーマを書く](https://github.com/tunapeanuts/notrium/blob/main/docs/themes.ja.md) にある。

## うまく描くコツ

### 3 つの決まり

ここにあるテーマは、どれも次の 3 つの決まりで描いている。
この決まりに従えば、何を描いても同じ落ち着いた見た目になる。

1. 画素ごとに、手前にあるものから順にそこに何があるかを確かめ、最初に見つかったものの色にする。
   湖の例では、水を空より先に確かめている。
2. すべてを 1 つの時計 `seconds` で動かす。
   時計が同じなら絵も同じになるので、時計を止めれば絵も止まる。
   ものは流れたりきらめいたりするが、点滅はしない。
3. 乱数の代わりに `noise::hash` を使う。
   どの窓が灯り、どの星が光るかがどのフレームでも同じになり、ちらつかない。

### 地平線を基準に組み立てる

`rows` と `horizon` は画素で数え、端末の 1 行が 2 画素にあたる。
notrium は地平線を上から 4 分の 1 ほどの位置に置く。
ギャラリーは、全画面では 3 分の 1、一覧の背景では 4 分の 1 の位置に置く。
地平線から下には一覧や枠が重なるので、見せたいものは地平線の 1.5 倍ほどの深さより上に置く。
位置は画素数で決め打ちせず、空や絵全体に対する割合で決める。
そうすれば、60 × 20 から 240 × 66 までのどの大きさでも同じ見た目を保てる。

### 軽く保つ

notrium もギャラリーも、景色が動いている間は 1 秒に 20 回ほどパノラマを描き直す。
画素ごとに `noise` を数回足し合わせる程度なら軽い。
町の形のように動かないのに計算が重いものは、大きさごとに一度だけ計算して取っておくとよい。
ここにあるテーマでの工夫は [テーマの描き方](techniques.ja.md#計算を軽く保つ) にある。

### ページの奥の淡い線

`page` は notrium のページの上に点字の点で線を引く。
ページの地の色は `PALETTE[1]` である。
この色より少しだけ明るい線なら、文字の奥で淡く見える。
`color::mix(PALETTE[1], light, 0.2)` あたりから試すとよい。

### タグ

タグは 3 つから 6 つ付ける。
時間帯、季節、何が描かれているか、どこの景色かを、`night`、`spring`、`cherry-blossom`、`japan` のように書く。
英小文字で書き、単語の間はハイフンでつなぐ。
ほかのテーマにあるタグを使い回すと、`#night` で探したときに一緒に見つかる。

## テーマが使えるもの

notrium はテーマを Ratatui とこのクレートだけでビルドし、端末に描く。
そのため、テーマは描くためのものだけを使う。

- Ratatui からは `buffer`、`layout`、`style`、`symbols`、`text`、`widgets` のモジュールを使える。
  このクレートはすべて使える。
  `std` からは、`f64::consts`、`cell`、`rc`、`ops`、`iter`、`cmp`、`collections` のように計算だけをするモジュールを使える。
  パスは、これらのクレート、型、`self`、`super` のどれかから書き始める。
  関数や定数は、その名前で取り込んで使う。
- マクロは `vec!`、`matches!`、`format!`、`write!`、`thread_local!` と、`assert!` や `panic!` の仲間を使える。
- 属性は、ドキュメント、lint、テストのためのものと、標準のトレイトの `#[derive]`、`#[inline]` を使える。
- 1 つのファイルの外には出ない。
  別のファイルを読み込む `mod`、`unsafe`、`extern`、制御文字のような表示されない文字は使わない。

`build.rs` は、ギャラリーをビルドする前に `themes/` と `ui/` のすべてのファイルを確かめ、それ以外のものを使った行を示す。

## 見てみる

```sh
cargo run -- lake-at-dawn                  # 全画面
cargo run -- lake-at-dawn --sketch         # notrium のページの奥の線
cargo run -- lake-at-dawn --png lake.png   # 絵を PNG に書き出す
cargo run                                  # ギャラリー。探して b を押すと背景になる
```

絵に書き出すと、その大きさのターミナルがなくても、その大きさでの配置を確かめられる。
`--size 80x24` は小さなターミナルでの見え方で描き、`--scale 4` は 1 つの画素を 4 倍の大きさにする。

コンパイラは誤りを `target/` の下にあるファイルの写しで報告するが、行番号は元のファイルと同じである。
`cargo test` は、すべてのテーマについて、何を描いたかが書いてあること、タグがあること、notrium が読む項目が正しいこと、どの大きさでも領域を埋めてパニックしないことを確かめる。
プルリクエストの前には、`rustfmt --edition 2024 themes/lake-at-dawn.rs` と `cargo clippy --all-targets` も通しておく。

## notrium で使う

ファイルを `~/.config/notrium/themes/`（notrium の `config.toml` と同じ場所にある `themes` フォルダ）に置いて、notrium を起動する。
初回はビルドに 1 分ほどかかることがある。
その後は、`t` か `Ctrl+T` で notrium に入っているテーマを順に切り替えた先に、このテーマが来る。
`--theme lake-at-dawn` で起動すれば、最初からこのテーマになる。
ファイルがビルドできなかったときにどうなるかは、notrium の [ビルドと失敗したとき](https://github.com/tunapeanuts/notrium/blob/main/docs/themes.ja.md#ビルドと失敗したとき) にある。

## ギャラリーに加える

ファイルを `themes/` に加えるプルリクエストを開く。
ギャラリーは、ほかのテーマと並べて一覧に載せ、一覧の背景にもランダムに出す。
CI は、上に挙げた確認をこのファイルにも行う。
ギャラリーに入ったテーマは、`notrium --add-theme lake-at-dawn` で notrium に取り込める。
[ギャラリーのページ](https://tunapeanuts.github.io/yozakura-gallery/) は、main が変わるたびに `themes/` から作り直される。
そのため、main に入ったテーマは、ファイルから描いた絵と一緒にページに載る。
ほかに足すものはない。
テーマごとに GitHub の Discussion も作られ、その投稿に付いた ❤️ が、ページの「いいね」として数えられる。
