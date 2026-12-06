---
type: ADR
title: 0.x の依存の互換な patch の更新とロックファイルの更新も、CI が通れば自動でマージする
description: ADR 0013 のうち、0.x の依存の更新をすべて個別の PR で確認する部分を置き換える。0.1.0 以上の 0.x の依存の patch の更新は 0.x 以外の minor と patch の更新と同じ PR にまとめ、ロックファイルの更新とともに CI が通れば自動でマージする。
tags:
  - renovate
  - dependencies
generated:
  by: claude-code/claude-opus-5-5
  at: 2026-12-07T00:40:00+09:00
sources:
  - id: renovate-configuration-options
    resource: https://docs.renovatebot.com/configuration-options/
    title: Configuration Options | Renovate Docs
  - id: cargo-semver
    resource: https://doc.rust-lang.org/cargo/reference/specifying-dependencies.html
    title: Specifying Dependencies - The Cargo Book
  - id: npm-semver
    resource: https://github.com/npm/node-semver
    title: npm/node-semver
---

# 0.x の依存の互換な patch の更新とロックファイルの更新も、CI が通れば自動でマージする

## Context and Problem Statement

ADR 0013「依存の更新は Renovate の共有プリセットで配布し、Dependabot は脆弱性のアラートだけに使う」は、0.x 以外の依存の minor と patch の更新を1つの PR にまとめて自動でマージし、0.x の依存の更新は minor でも破壊的な変更を含みうるので個別の PR で確認すると決めた。ロックファイルの更新については曜日だけを決め、自動でマージするかどうかは決めていない。そのため、ロックファイルの更新は `config:best-practices` の既定のとおり自動ではマージされない。

Rust の crate には 0.x のものが多く、conceptory でも globset、ignore、jsonschema などの patch の更新が週ごとに個別の PR になっている。これらの PR とロックファイルの更新の PR は、人間がマージするまで残り続ける。2026-12-07 の時点で、conceptory には Renovate の PR が6つ開いたままだった。

0.x の依存の更新とロックファイルの更新のうち、どこまでを CI だけで確認して自動でマージすべきか。

## Decision Drivers

- 人間が確認する PR を、互換性を壊しうる更新に絞ること
- 自動でマージする基準を、パッケージマネージャーが互換とみなす範囲にそろえること
- どのエコシステムでも同じ基準が働くこと

## Considered Options

- a. 0.1.0 以上の 0.x の依存の patch の更新とロックファイルの更新を自動でマージする
- b. Renovate が破壊的でないと判定する更新をすべて自動でマージする
- c. ADR 0013 のまま、0.x の依存の更新とロックファイルの更新を人間が確認する

## Decision Outcome

採用した選択肢: **a**

Cargo と npm はどちらも、`0.y.z`（y は1以上）から `0.y.z'` への更新を互換とみなし、`0.y` から `0.(y+1)` への更新と `0.0.z` のあらゆる更新を破壊的とみなす[^cargo-semver][^npm-semver]。依存を新しく解決し直せば、パッケージマネージャーは前者の範囲で最新のバージョンを選ぶ。そこで、0.1.0 以上の 0.x の依存の patch の更新は、0.x 以外の依存の minor と patch の更新と同じ PR にまとめ、CI が通れば自動でマージする。0.x の依存の minor の更新と 0.0.x の依存の更新は、これまでどおり個別の PR で確認する。

Renovate の `matchCurrentVersion` は、ロックファイルがあればロックファイルに記録されたバージョンと比べる[^renovate-configuration-options]。そのため、マニフェストに `0.4` や `^0.4.1` のように範囲が書かれていても、0.x かどうかを正規表現で判定できる。

ロックファイルの更新も、CI が通れば自動でマージする。Cargo.lock と pnpm-lock.yaml の更新は、マニフェストが許す範囲の中でしかバージョンを上げない。flake.lock の更新には範囲がなく、nixpkgs などの入力を追跡しているブランチの最新のコミットに上げる。それでも、flake の検査がパッケージをビルドし直して検査するので、動かなくなる更新は CI で止まる。

この決定によって、次の部分を置き換える。

| ADR      | 置き換える部分                                                          | 置き換え後                                                                                                                                                                                   |
| -------- | ----------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| ADR 0013 | 0.x の依存は minor でも破壊的な変更を含みうるので、個別の PR で確認する | 0.1.0 以上の 0.x の依存の patch の更新は、0.x 以外の依存の minor と patch の更新と同じ PR にまとめて自動でマージする。0.x の依存の minor の更新と 0.0.x の依存の更新は、個別の PR で確認する |

### Consequences

- Good: 0.x の crate の patch の更新とロックファイルの更新が、人間の操作なしに取り込まれる。
- Good: 人間が確認する PR は、メジャーアップデート、0.x の minor の更新、0.0.x の更新だけになる。
- Bad: patch の更新で互換性を壊す 0.x の依存があると、CI が検査しない部分の不具合は見逃されやすい。
- Bad: 0.x の依存の patch の更新が1つでも CI を通らなければ、同じ PR にまとめた更新がすべて止まる。

### Confirmation

`renovate-config-validator` でプリセットの書式を検査する。また、conceptory の Renovate の PR で、0.1.0 以上の 0.x の crate の patch の更新が non-major の PR にまとまり、0.x の minor の更新が個別の PR に残ることを確認する。

## Pros and Cons of the Options

### a. 0.1.0 以上の 0.x の依存の patch の更新とロックファイルの更新を自動でマージする

- Good: 自動でマージする範囲は、Cargo や npm が互換とみなす範囲に一致する。
- Bad: 0.x の依存を区別するために、プリセットの規則が1つ増える。

### b. Renovate が破壊的でないと判定する更新をすべて自動でマージする

- Good: Renovate の `matchIsBreaking` だけで基準を書ける。
- Bad: Renovate は Cargo の 0.x の minor の更新を破壊的と判定するが、npm の 0.x の minor の更新は破壊的と判定しない[^renovate-configuration-options]。npm の依存では、互換性を壊しうる更新まで自動でマージされる。

### c. ADR 0013 のまま、0.x の依存の更新とロックファイルの更新を人間が確認する

- Good: 自動でマージする範囲が広がらない。
- Bad: 0.x の依存の多いリポジトリでは、マージを待つ PR が週ごとに増える。

## More Information

自動でマージするには、Renovate の PR で CI が完走する必要がある。conceptory では、Renovate が更新できない flake.lock と nix/build.nix を renovate-follow-up ワークフローが Renovate のブランチにコミットする。これまでは `GITHUB_TOKEN` でコミットしていたので、コミットに対する pull request のワークフローが承認待ちになり、必須の status check が通らなかった。そこで、GitHub App のトークンでコミットし、通常の push と同じように CI を起動させる。

[^renovate-configuration-options]: `matchCurrentVersion` が比べる `currentVersion` は、ロックファイルのバージョン、解決したバージョン、マニフェストに書かれた値の順に選ばれる。`matchIsBreaking` は、破壊的な変更を独自に定めるバージョニング（Cargo など）ではその定めを使い、それ以外では `updateType` が `major` の更新を破壊的とする。

[^cargo-semver]: Cargo は `0.y.z`（y は1以上）を `>=0.y.z, <0.(y+1).0` と解釈し、`0.0.z` を `>=0.0.z, <0.0.(z+1)` と解釈する。

[^npm-semver]: npm の `^` は、左から最初の0でない要素を変えない更新を許す。`^0.y.z`（y は1以上）は `<0.(y+1).0` までを、`^0.0.z` は `<0.0.(z+1)` までを許す。
