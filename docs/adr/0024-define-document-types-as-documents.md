---
type: ADR
title: 文書の type を、frontmatter にスキーマを書いた DocumentType の文書で定義する
description: ADR 0000、0002、0004、0006 のうち、type ごとのスキーマとテンプレートの置き場所を定めた部分を置き換える。type ごとに DocumentType の文書を書き、frontmatter にスキーマを、本文にテンプレートと書き方を書く。
tags:
  - okf
  - documentation
generated:
  by: claude-code/claude-opus-5-5
  at: 2026-11-29T17:40:00+09:00
sources:
  - id: okf-types
    resource: https://github.com/open-knowledge-format/open-knowledge-format/blob/main/SPEC.md
    title: Open Knowledge Format (OKF) Version 0.3
---

# 文書の type を、frontmatter にスキーマを書いた DocumentType の文書で定義する

## Context and Problem Statement

OKF の文書は `type` で種類を表す（ADR 0001「ドキュメントを OKF bundle として書く」）。conceptory は type ごとの規約を3つの場所に分けて書いている。frontmatter のスキーマは `schemas/` の JSON Schema に書き（ADR 0002「conceptory CLI を Rust で実装し OKF 周りの機能をその1つとして提供する」）、ADR のテンプレートは `templates/decision.md` に置き（ADR 0000「意思決定を MADR 4.0 形式の ADR で記録する」）、書き方の方針は ADR と skill に書いている。下流のリポジトリは独自の type のスキーマを `schemas/` に置き、`conceptory okf check --schemas schemas` のようにディレクトリを渡している。

この構成には次の問題がある。

- ある type の規約を知るには、スキーマとテンプレートと ADR を別々に読む必要があり、どれか1つを更新したときにほかとずれやすい。
- テンプレートがあるのは ADR だけで、StyleGuide や下流の type には、書き始めるときに複製する雛形がない。
- `schemas/` は OKF の文書ではないので、viewer で閲覧できず、ほかの文書からリンクしても文書どうしの関係として扱われない。

type ごとの規約を、どこにどのような形式で書くべきか。

## Decision Drivers

- 1つの type の規約を1か所で読めること
- 人間とコーディングエージェントが、ほかの文書と同じ方法で規約を読めること
- conceptory CLI が frontmatter を機械的に検査できること
- 下流のリポジトリが、独自の type を conceptory と同じ方法で定義できること

## Considered Options

- a. 今の構成を保つ
- b. type ごとに説明の文書を書き、スキーマは JSON Schema のファイルとしてその隣に置く
- c. type ごとに DocumentType の文書を書き、frontmatter にスキーマを、本文にテンプレートと書き方を書く

## Decision Outcome

採用した選択肢: **c**

type を定義する文書の `type` は `DocumentType` とする。DocumentType の文書は frontmatter の `x-conceptory-defines` に定義する type の値を書き、`x-conceptory-schema` にその type の frontmatter が満たす JSON Schema を YAML で書く。本文には、`## テンプレート` の節に frontmatter を含むテンプレートを Markdown のコードブロックで書き、`## 書き方` の節にテンプレートだけでは伝わらない方針を書く。スキーマとテンプレートが1つの OKF の文書に収まるので、規約を1か所で読め、viewer ではほかの文書と同じように閲覧できる。

conceptory CLI は、検査する OKF bundle のすべての DocumentType の文書から type の定義を集める。conceptory が下流へ配布する type（ADR、StyleGuide、DocumentType）は、ADR 0006「横断の規約は配布物で示し ADR には決定の理由を記録する」に従って `guides/types/` に置き、conceptory CLI に組み込む。下流のリポジトリは独自の type を自身の OKF bundle の `types/`（たとえば `docs/types/`）に置く。OKF bundle の中の定義は組み込みの定義より優先し、同じ type を OKF bundle の中で2回定義すると報告する。type の定義は OKF bundle から見つけるので、`--schemas` は廃止する。

すべての type に共通する規約は、conceptory CLI に組み込んだ共通のスキーマで定める。conceptory CLI は、各 type のスキーマに共通のスキーマと `type` の値の制約を加えて検査する。共通のスキーマにも type のスキーマにもないキーは誤りとして報告するが、`x-` で始まり `x-conceptory-` で始まらないキーはほかのツールが加えた拡張キー（ADR 0023「OKF v0.3 に従い、廃止を status で表して conceptory が定めるキーに x-conceptory- を付ける」）とみなして受け入れる。これまでは各スキーマが共通のスキーマへの参照と未知のキーの拒否を自ら書いていたが、これらは conceptory CLI が加えるので、type のスキーマにはその type に固有の規約だけを書けばよい。

この決定によって、次の部分を置き換える。

| ADR      | 置き換える部分                                                                                                             | 置き換え後                                                                                                                        |
| -------- | -------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------- |
| ADR 0000 | 新しい ADR は `templates/decision.md` を複製して書く                                                                       | `guides/types/adr.md` のテンプレートを複製して書く                                                                                |
| ADR 0002 | frontmatter が `schemas/` に置いた JSON Schema を満たすことを検査する                                                      | frontmatter が DocumentType の文書のスキーマを満たすことを検査する                                                                |
| ADR 0004 | StyleGuide のスキーマを `schemas/style-guide.schema.json` で定め、skill の `assets/` に ADR のテンプレートへのリンクを置く | StyleGuide のスキーマを `guides/types/style-guide.md` で定め、skill の `references/types/` に DocumentType の文書へのリンクを置く |
| ADR 0006 | 配布物に `schemas/` のスキーマを含める                                                                                     | スキーマは `guides/types/` の DocumentType の文書に含まれる                                                                       |

本文の構造の検査は、これまでどおり type ごとの検査として conceptory CLI が行う。DocumentType の文書のテンプレートは書き手が複製するためのものであり、conceptory CLI はテンプレートから本文の構造を読み取らない。

### Consequences

- Good: 1つの type の規約（スキーマ、テンプレート、書き方）を1つの文書で読める。
- Good: どの type にもテンプレートを用意する場所ができる。
- Good: 下流のリポジトリは、独自の type を conceptory と同じ方法で定義でき、conceptory CLI に引数を渡す必要がない。
- Good: type のスキーマから共通の規約への参照と未知のキーの拒否がなくなり、短くなる。
- Bad: スキーマを YAML の frontmatter に書くので、JSON Schema のファイルに対するエディタの補完と検査が使えない。スキーマの誤りは conceptory CLI を実行するまでわからない。
- Bad: 下流のリポジトリは `schemas/` のスキーマを DocumentType の文書に書き換え、`--schemas` を外す必要がある。

### Confirmation

conceptory CLI の `conceptory okf check` を CI で実行する。DocumentType の文書のスキーマを構築できないこと（`type-schema`）、同じ type の重複した定義（`type-duplicate`）、定義のない type の文書（`unknown-type`）を報告する。DocumentType の文書自身も DocumentType の定義のスキーマで検査する。

## Pros and Cons of the Options

### a. 今の構成を保つ

- Good: 移行の手間がない。
- Good: スキーマを JSON Schema のファイルとして書くので、エディタの補完と検査が使える。
- Bad: 1つの type の規約が3つの場所に分かれる。
- Bad: スキーマは OKF の文書ではないので、viewer で閲覧できない。

### b. type ごとに説明の文書を書き、スキーマは JSON Schema のファイルとしてその隣に置く

- Good: スキーマを JSON Schema のファイルとして書くので、エディタの補完と検査が使える。
- Good: テンプレートと書き方を1つの文書で読める。
- Bad: スキーマと説明の文書が別のファイルなので、片方だけを更新するとずれる。
- Bad: 説明の文書とスキーマのファイルを対応づける規則が別に必要になる。

### c. type ごとに DocumentType の文書を書き、frontmatter にスキーマを、本文にテンプレートと書き方を書く

- Good: 1つの type の規約を1つの文書で読める。
- Good: スキーマも OKF の文書の一部なので、viewer で閲覧できる。
- Bad: JSON Schema のファイルに対するエディタの補完と検査が使えない。

## More Information

OKF v0.3 は type の値を中央で登録せず、type を定義する仕組みも持たない[^okf-types]。DocumentType の文書は conceptory の規約であり、ほかの OKF consumer にとっては `type: DocumentType` という未知の type の文書として扱われる。

[^okf-types]: Open Knowledge Format (OKF) Version 0.3 の §4.1 は type の値を中央で登録しないとし、§1 は type の固定の分類を定めることを目標に含めないとしている。
