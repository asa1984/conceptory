---
type: ADR
title: OKF v0.3 に従い、廃止を status で表して conceptory が定めるキーに x-conceptory- を付ける
description: ADR 0000 と ADR 0001 のうち廃止の表し方を定めた部分を置き換える。OKF bundle を OKF v0.3 に従わせ、廃止は status と superseded_by で表し、conceptory が定める frontmatter のキーには x-conceptory- を付ける。
tags:
  - okf
  - documentation
x-conceptory-terms:
  - term: 拡張キー
generated:
  by: claude-code/claude-opus-5-5
  at: 2026-11-29T16:40:00+09:00
sources:
  - id: okf-spec-v0-3
    resource: https://github.com/open-knowledge-format/open-knowledge-format/blob/main/SPEC.md
    title: Open Knowledge Format (OKF) Version 0.3
---

# OKF v0.3 に従い、廃止を status で表して conceptory が定めるキーに x-conceptory- を付ける

## Context and Problem Statement

conceptory はドキュメントを OKF v0.2 の OKF bundle として書いている（ADR 0001「ドキュメントを OKF bundle として書く」）。その後 OKF の仕様は GoogleCloudPlatform/open-knowledge-format から open-knowledge-format/open-knowledge-format に移り、v0.3 が公開された[^okf-spec-v0-3]。v0.3 には、conceptory の規約に関わる変更が3つある。

- 廃止された文書を `status: deprecated` で表し、置き換える文書を `superseded_by` で指す仕組みが加わった。v0.2 は廃止を表す手段を持たないので、conceptory は `status` を使わず、独自の `deprecated-by` で廃止を表している（ADR 0000「意思決定を MADR 4.0 形式の ADR で記録する」）。
- 仕様が定めない frontmatter のキーを **拡張キー** と呼び、将来のバージョンが `x-` で始まるキーを定義しないことを保証した。そのうえで、拡張キーの名前は `x-<producer>-<name>` にするよう求めている。conceptory が定める `terms` と `vocabulary` はこの形になっておらず、将来のバージョンが同じ名前のキーを別の意味で定義するおそれがある。
- `/` で始まらないパスを、そのパスを書いたファイルのディレクトリから解決するようになった。v0.2 の例は bundle のルートから解決していたので、v0.3 はこれを破壊的な変更として挙げている。

conceptory の OKF bundle をどのバージョンに従わせ、v0.3 で加わった仕組みと conceptory の規約をどう整理すべきか。

## Decision Drivers

- conceptory 以外の OKF consumer も、廃止された文書と置き換える文書を読み取れること
- conceptory の定めるキーが、OKF の将来のバージョンで定義されるキーと衝突しないこと
- 下流のリポジトリの移行が機械的な書き換えで済むこと

## Considered Options

- a. OKF v0.2 に留まる
- b. OKF v0.3 に従い、conceptory の規約は変えない
- c. OKF v0.3 に従い、廃止を `status` と `superseded_by` で表す。conceptory が定めるキーの名前は変えない
- d. OKF v0.3 に従い、廃止を `status` と `superseded_by` で表す。conceptory が定めるキーには `x-conceptory-` を付ける

## Decision Outcome

採用した選択肢: **d**

v0.3 が加えた仕組みで conceptory の独自の規約を置き換えられるのは、廃止の表し方である。そこで廃止された文書には `status: deprecated` を書き、置き換える文書を `superseded_by` に bundle-relative のパスで書く。`status` に書ける値は `deprecated` だけとする。`stable` は `status` を省略したときの値なので書く必要がなく、`draft` は提案中の決定を PR 上で議論する運用（ADR 0000）に合わないからである。

`superseded_by` が指すのは、廃止を決めた文書ではなく、廃止された文書を置き換える文書である。ADR では廃止を決めた新しい ADR がそのまま置き換える文書になるので、廃止された ADR には `superseded_by` を必ず書き、ADR を指させる。ADR 以外の文書は、置き換える文書がなければ `superseded_by` を省略してよい。一方で `status: deprecated` を書かずに `superseded_by` だけを書くことはできない。v0.3 では `superseded_by` が `status: deprecated` と組み合わせたときにしか意味を持たないからである。

conceptory が定める frontmatter のキーには `x-conceptory-` を付け、`terms` は `x-conceptory-terms` に、`vocabulary` は `x-conceptory-vocabulary` に改める。conceptory がこれから定めるキーも同じ形にする。conceptory CLI は改める前の名前のキーを見つけると、新しい書き方を示して報告する。

パスの解決の変更は conceptory の文書に影響しない。conceptory は frontmatter のパスを bundle-relative で書き（ADR 0001）、v0.3 もこの書き方を有効なものとして扱うからである。ただし viewer はほかの bundle も表示するので、両方の書き方のパスを解決する。

v0.3 にはこのほかに、OKF bundle のルートの `index.md` に `title`、`description`、`license` と拡張キーを書けるようにする変更がある。conceptory CLI は、これらのキーをルートの `index.md` に書くことを認める。

### Consequences

- Good: 廃止された文書と置き換える文書を、conceptory を知らない OKF consumer も読み取れる。
- Good: OKF の将来のバージョンがどのようなキーを定めても、conceptory のキーと衝突しない。
- Bad: キーの名前が長くなり、frontmatter を書く手間が増える。
- Bad: 下流のリポジトリは conceptory CLI を更新するときに frontmatter を書き換える必要がある。
- Bad: OKF は 1.0 より前のバージョンで破壊的な変更を許しているので、v0.4 でも規約を見直す可能性がある。

### Confirmation

conceptory CLI の `conceptory okf check` を CI で実行し、ルートの `index.md` が `okf_version: "0.3"` を宣言していることと、改める前の名前のキーが残っていないことを検査する。`status` と `superseded_by` の組み合わせは frontmatter のスキーマで、廃止された ADR を置き換える文書が ADR であることは conceptory CLI で検査する。

## Pros and Cons of the Options

### a. OKF v0.2 に留まる

- Good: 文書と conceptory CLI のどちらも変えずに済む。
- Bad: 仕様は v0.3 に移っており、v0.2 は改訂されない。
- Bad: `deprecated-by` は conceptory の独自のキーなので、ほかの OKF consumer は廃止された文書も有効な文書として扱う。

### b. OKF v0.3 に従い、conceptory の規約は変えない

- Good: `okf_version` を書き換えるだけで済む。
- Bad: v0.3 が廃止を表す仕組みを用意したのに、conceptory だけが別のキーで廃止を表すことになる。
- Bad: `terms` と `vocabulary` は、OKF の将来のバージョンと衝突するおそれが残る。

### c. OKF v0.3 に従い、廃止を `status` と `superseded_by` で表す。conceptory が定めるキーの名前は変えない

- Good: 廃止された文書をほかの OKF consumer も読み取れる。
- Good: 既存のキーの名前が変わらないので、下流の書き換えが少ない。
- Bad: v0.3 が拡張キーに求める名前の形に従わず、OKF の将来のバージョンと衝突するおそれが残る。

### d. OKF v0.3 に従い、廃止を `status` と `superseded_by` で表す。conceptory が定めるキーには `x-conceptory-` を付ける

- Good: 廃止された文書をほかの OKF consumer も読み取れる。
- Good: v0.3 が拡張キーに求める名前の形に従うので、OKF の将来のバージョンと衝突しない。
- Bad: キーの名前が長くなる。
- Bad: 下流の書き換えが最も多い。

## More Information

v0.3 の仕様には公開日が書かれていない。この ADR は 2026-11-29 に open-knowledge-format/open-knowledge-format の main ブランチで読んだ仕様に基づく。OKF の仕様が v0.4 に改訂されたときは、この ADR の決定を見直す。

[^okf-spec-v0-3]: Open Knowledge Format (OKF) Version 0.3。§4.1 が拡張キーの名前を、§5.4 が `status` と `superseded_by` を、§6 がパスの解決を定める。§13 が v0.2 からの変更をまとめている。
