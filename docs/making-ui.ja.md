# ui の作り方

[English](making-ui.md)

ui は [notrium](https://github.com/tunapeanuts/notrium) の Graph（Vault を町として見せる画面）の見た目を決める 1 つの Rust ファイルで、[`ui/`](../ui/) に置く。
絵はこのクレートの `town` モジュールの道具で描く。
書き始めるときは、notrium に入っている [`ui/european.rs`](../ui/european.rs) と [`ui/japanese.rs`](../ui/japanese.rs) を手本にするとよい。

## ui が描くもの

Graph では、強くリンクし合うノートが集まって 1 つの建物になり、各ノートはリンクの数に応じて建物の一部分になる。
リンクのないノートは建物から離れて単独で立つ。

町の組み立ては notrium が決める。
どのノートがどの種類の建物になり、建物のどこに立つか、地図の上で何がどこに来るか、何色で描くかまでが notrium の仕事である。
ui はその結果を受け取り、渡された色で次のものを描く。

- 種類ごとの建物の正面：壁、階、屋根や塔からなる骨組みと、各階の各区画に立つ部分
- 単独のノートの列
- 町の地図の上に置く、各建物のミニチュア
- 地図の通りに立つ人や物（単独のノートの居場所）

このほかに、凡例に出すための名前を建物の種類と部分に付ける。

| 種類 | ノートのつながり方 | `european.rs` | `japanese.rs` |
| --- | --- | --- | --- |
| `Kind::Hub` | 1 つの中心の周りに集まる | Baroque | Hall |
| `Kind::Chain` | 鎖状につながる | Gothic | Castle |
| `Kind::Other` | その中間か、ノートが少ない | Romanesque | House |

| 部分 | ノート | `european.rs` | `japanese.rs` |
| --- | --- | --- | --- |
| `Part::Main` | 建物の中でいちばんリンクが多い | Portal | Gate |
| `Part::Many` | リンクが 3 本以上 | Great window | Lattice window |
| `Part::Two` | リンクが 2 本 | Window | Window |
| `Part::One` | リンクが 1 本（道の行き止まり） | Statue | Lantern |
| `Part::Alone` | リンクがない | Column | Pillar |

## 書く項目

`ui/harbour.rs` として保存すれば ui `harbour` になる。
名前はファイル名から `.rs` を除いたものなので、ファイル名は英小文字、数字、ハイフンで書く。
テーマと同じく `Cargo.toml` も `main` もいらないが、テーマと違って次の項目はすべて必要で、どれも `pub` にする。

| 項目 | 役割 |
| --- | --- |
| `//!` の行 | 何を描いたか。最初の文が題になる |
| `const TAGS: [&str; N]` | ギャラリーで探すための言葉 |
| `const AUTHOR: &str` | 作った人の GitHub の名前（`@` なし）。ギャラリーのページに載る。`""` なら名前を出さない |
| `const KINDS: [&str; 3]` | 建物の種類の名前。上の表の順に並べる |
| `const PARTS: [&str; 5]` | 部分の名前。上の表の順に並べる |
| `fn frame(pen: &mut Pen, kind: Kind, heights: &[usize], ink: &Ink)` | 建物の壁、階、屋根や塔。`heights` は区画ごとの階数で、左から並ぶ |
| `fn piece(pen: &mut Pen, kind: Kind, (bay, storey): (usize, usize), piece: Option<&Piece>, ink: &Ink)` | ある階のある区画に立つもの。ノートがない区画では `None` |
| `fn alone(pen: &mut Pen, index: usize, seed: usize, color: Color)` | 列の `index` 番目に立つ単独のノート。`seed` は同じノートならいつも同じ値 |
| `fn miniature(kind: Option<Kind>, notes: usize, tier: usize) -> &'static [&'static str]` | ノート `notes` 個の建物を、町の地図の上に大きさ `tier` で描いたもの。種類が `None` なら単独のノートで、notrium がそこに入っていくときに大きくなっていく絵 |
| `const STREET: &[(&[&str], &[&str])]` | 通りに立つ人や物 |

`Pen`、`Kind`、`Part`、`Ink`、`Piece` は `yozakura_gallery::town` から、`Color` は `ratatui::style` から使う。

## 建物を描く

ペンは点字の点で描き、1 つのセルには横 2 個、縦 4 個の点が入る。
点を打つには `dot`、`line`、`path` を使い、長方形の下のセルを暗くするには `shade` を使う。
位置は点の数を単位にした `(x, y)` で表し、`x` は建物の左端から右へ、`y` は建物の立つ地面から上へ数える。
端数は最も近い点に丸められる。

- 1 区画の幅と 1 階の高さはどちらも `BAY`（16）点である。
  したがって、区画 `b`、階 `s` は `x` が `16 * b` から `16 * (b + 1)`、`y` が `16 * s` から `16 * (s + 1)` の範囲を占める。
  notrium はまず `frame` を呼び、続けて各階の各区画について `piece` を 1 回ずつ呼ぶ。
- 屋根や塔は最上階から `CROWN`（16）点まで上に出てよいが、地面より下には何も描かない。
  軒や蛇腹は建物の左右に少しはみ出してもよく、画面に収まる建物なら notrium が左右に 2 セルずつ空けておく。
- 単独のノート 1 つの幅は `COLUMN`（10）点で、`10 * index` から始まる。
  高さは 1 階分と屋根や塔の分まで使える。
- 色は渡されたものを使う。
  骨組みとノートのない区画には `ink.frame` と `ink.faint`、部分には `piece.color` を使い、開口部の暗がりは `piece.depth` で `shade` する。
  選んだノートを金色にし、それとリンクするノートを明るくし、テーマのパレットで全体の色を置き換えるのは notrium なので、ui が自分で色を選ぶ必要はない。

## 町の地図を描く

- ミニチュアは点字の点を上の行から並べた文字列で、点のあるところを `#`、ないところを `.` で書く。
  どの行も同じ幅にし、いちばん下の行で地面に立たせる。
  大きさは `town::miniature_room(notes, tier)` 以下、つまり tier 0 で 8 × 8 点、1 で 12 × 12 点、2 で 18 × 16 点、3 で 26 × 16 点までに収める。
  ただし、ノートが 1 つの建物は 6 × 8 点までである。
  notrium は建物のノートの数に見合った tier を選ぶが、町を小さく描くときはそれより小さい tier にする。
- `STREET` の人や物はそれぞれ 2 つの大きさで書く。
  1 つは横 4 点、縦 8 点のもの、もう 1 つは町を小さく描くときのための 1 セル分（横 2 点、縦 4 点）のものである。
  notrium は単独のノートごとに 1 つを選び、同じノートにはいつも同じものを使う。
- 地図の色は notrium が付ける。

## 確かめる

```sh
cargo run -- --in ui harbour   # 全画面。建物の種類ごとの正面図、単独のノート、町の地図
cargo run -- --in ui           # ギャラリーの ui の一覧。Tab でテーマの一覧に移る
```

アプリは `ui/` のファイルをすべて組み込み、notrium が Graph を描く石の色（テーマの色が付く前の色）で ui を描く。
ui が使えるのも [テーマが使えるもの](making-themes.ja.md#テーマが使えるもの) だけで、アプリのビルド前に `build.rs` がそれを確かめる。

テストを走らせるには、[`tests/ui.rs`](../tests/ui.rs) の `UIS` に今ある 2 つと同じように `#[path]` のモジュールとして加え、`cargo test --test ui` を実行する。
このテストは、説明とタグがあること、建物の種類と部分にすべて名前があること、そして描いたものがどれも上に挙げた範囲に収まることを確かめる。
プルリクエストの前には `cargo fmt` と `cargo clippy --all-targets` も通しておく。

## notrium で使う

自分の ui を使うには、ファイルを `~/.config/notrium/ui/` に置く。
notrium は初回にそれをビルドし（1 分ほどかかることがある）、その後は Graph で `u` を押していくと、はじめから入っているヨーロッパ風と日本風の後に出てくる。
`notrium --ui NAME` で起動時に指定することも、自分のテーマの `ARCHITECTURE` で指定することもできる。
`u` でも `--ui` でも選んでいなければ、テーマが `ARCHITECTURE` で指定した ui が使われる。

ファイルがビルドできないときは、ステータス行にその旨が出る。
描いている途中で ui が panic したときはステータス行にその場所が出て、町はヨーロッパ風で描かれる。

ギャラリーの `ui/` に入った ui は `notrium --add-ui NAME` で notrium に取り込める。
