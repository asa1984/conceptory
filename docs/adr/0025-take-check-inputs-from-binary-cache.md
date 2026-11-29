---
type: ADR
title: conceptory の checks のビルドに必要なパスを、Magic Nix Cache ではなくバイナリキャッシュから取得する
description: ADR 0021 のうち、conceptory の CI が自分の checks のために Magic Nix Cache を使う部分を置き換える。main への push のたびに checks と packages.ci のビルドに必要なパスを x86_64-linux のバイナリキャッシュに置き、pull request の CI はそこから取得する。
tags:
  - nix
  - ci
generated:
  by: claude-code/claude-opus-5-5
  at: 2026-11-29T23:45:00+09:00
sources:
  - id: r2-pricing
    resource: https://developers.cloudflare.com/r2/pricing/
    title: "Cloudflare R2: Pricing"
  - id: crane-api
    resource: https://crane.dev/API.html
    title: "crane: API Reference"
---

# conceptory の checks のビルドに必要なパスを、Magic Nix Cache ではなくバイナリキャッシュから取得する

## Context and Problem Statement

ADR 0021「conceptory の CI がビルドしたパッケージを Cloudflare R2 のバイナリキャッシュで配る」は、下流が使うパッケージを R2 のバイナリキャッシュに置き、conceptory の CI は自分の `checks` のために Magic Nix Cache を使い続けると決めた。Magic Nix Cache はジョブの最後に、そのジョブでストアに加わったパスを GitHub Actions のキャッシュに書き込む。

この書き込みが pull request の CI の大半を占めている。pre-merge-check の flake ジョブは約10分かかり、そのうち `nix flake check` は約100秒で、残りの約470秒は Magic Nix Cache が332個のパスを1つずつ書き込む時間である。書き込むパスのほとんどは、同じジョブが直前に Magic Nix Cache から取得したものか、cache.nixos.org から取得できるものである。main への push でも同じ時間がかかる。

conceptory の CI は、checks のビルドに必要なパスをどこから取得すべきか。

## Decision Drivers

- pull request の CI の待ち時間を短くすること
- レビュー前のコードでビルドしたものに署名しないこと
- R2 のストレージの料金が無料枠を大きく超えないこと

## Considered Options

- a. Magic Nix Cache を使い続ける
- b. checks のビルドに必要なパスもバイナリキャッシュに置き、Magic Nix Cache を使わない
- c. キャッシュを使わず、pull request の CI が依存をすべてビルドする

## Decision Outcome

採用した選択肢: **b**

バイナリキャッシュに書き込むジョブは main への push で実行する。このジョブは、x86_64-linux のランナーでは flake の `checks` と `packages.ci` もビルドし、これらの derivation のビルド時のクロージャのうち cache.nixos.org から取得できないパスをキャッシュに置く。これには Rust のツールチェーン、crane が依存の crate だけをビルドした結果、crate のソース、viewer の pnpm の依存が含まれる。pre-merge-check は x86_64-linux のランナーでだけ実行するので、ほかのシステムでは置かない。pre-merge-check は Magic Nix Cache を使わず、これらのパスをバイナリキャッシュから取得する。pull request の CI がビルドするのは、conceptory 自身の crate と、変更されたソースから作る derivation だけになる。

crane の clippy とテストの derivation は、何も指定しなければ cargo の target ディレクトリを出力に含める[^crane-api]。checks の出力を使って何かをビルドすることはないので、target ディレクトリを出力に含めない。含めたままでは、キャッシュに置くものが1つのリビジョンあたり数百 MB 増える。

署名と書き込みの権限は ADR 0021 のとおりで、キャッシュに書き込むのは main ブランチへの push で実行するジョブだけである。pull request の CI がビルドしたものは、後の実行のために残らない。

この決定によって、次の部分を置き換える。

| ADR      | 置き換える部分                                                           | 置き換え後                                                                                                          |
| -------- | ------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------------------------------- |
| ADR 0021 | conceptory の CI は自分の `checks` のために Magic Nix Cache を使い続ける | conceptory の CI は自分の `checks` のビルドに必要なパスを x86_64-linux のバイナリキャッシュに置き、そこから取得する |

### Consequences

- Good: pull request の CI は Magic Nix Cache の書き込みを待たない。
- Bad: Cargo.lock を変える pull request（主に Renovate のもの）は、main に取り込まれるまで実行のたびに依存の crate をビルドする。Magic Nix Cache では、同じ pull request の2回目以降の実行は1回目のビルドの結果を使えた。
- Bad: main への push のたびに、pre-merge-check とは別に x86_64-linux のランナーで checks をビルドする。
- Bad: バケットに置くものが増える。aarch64-darwin で数えると、checks と `packages.ci` のために置くパスは387個あり、NAR の大きさは圧縮する前で約 1.9 GB ある。その大半は Rust のツールチェーン（約 0.9 GB）、viewer の pnpm の依存（約 560 MB）、依存の crate をビルドした結果（約 160 MB）であり、それぞれツールチェーン、pnpm-lock.yaml、Cargo.lock を変えたときに新しく置かれる。30日より前のものは消すので、週に1回程度の更新であれば数 GB に収まり、R2 のストレージの無料枠（月に 10 GB）を超えない見込みである[^r2-pricing]。

### Confirmation

ADR 0021 の確認のジョブは、x86_64-linux のランナーでは `packages.ci`、依存の crate をビルドした結果、crate のソースを `--max-jobs 0` でビルドする。これらがキャッシュになければビルドが失敗する。また、pre-merge-check の所要時間を Magic Nix Cache を使っていたときと比べる。

## Pros and Cons of the Options

### a. Magic Nix Cache を使い続ける

- Good: 変更の手間がない。
- Good: pull request の CI がビルドしたものを、同じ pull request の後の実行で使える。
- Bad: 実行のたびに、書き込みに約8分かかる。

### b. checks のビルドに必要なパスもバイナリキャッシュに置き、Magic Nix Cache を使わない

- Good: pull request の CI は、取得したパスを書き込み直さない。
- Good: 署名と書き込みの仕組みは ADR 0021 のものをそのまま使える。
- Bad: バケットの容量が増える。
- Bad: Cargo.lock を変える pull request は、main に取り込まれるまで依存の crate をビルドする。

### c. キャッシュを使わず、pull request の CI が依存をすべてビルドする

- Good: キャッシュに置くものが増えない。
- Bad: すべての pull request が、依存の crate と Rust のツールチェーンを毎回用意する。

## More Information

[^crane-api]: crane の `cargoClippy` と `cargoTest` は、`doInstallCargoArtifacts` を指定しなければ、ビルドした target ディレクトリを出力に含める。

[^r2-pricing]: R2 の Standard のストレージは、月に 10 GB-month まで無料である。
