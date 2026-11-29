---
type: ADR
title: "{課題と解決策を端的に表すタイトル}"
description: "{決定の内容を一文で要約}"
tags:
  - "{タグ}"
generated:
  by: "{作成者またはコーディングエージェント名}"
  at: "{YYYY-MM-DDThh:mm:ss+09:00}"
# 新しい用語を導入するときに限り書く。用語は本文の初出の箇所で太字にする。
# avoid には別の文脈で使われにくい表記だけを書く。省略してもよい。
# x-conceptory-terms:
#   - term: "{正しい表記}"
#     avoid:
#       - "{避けるべき表記}"
# 廃止されたときに限り書く。superseded_by は置き換える ADR を bundle-relative のパスで指す。
# status: deprecated
# superseded_by: /adr/NNNN-title-with-dashes.md
---

# {課題と解決策を端的に表すタイトル}

## Context and Problem Statement

{意思決定の背景となる文脈や課題を説明する。2〜3 文程度の散文、または起承転結形式の経緯を記述する。疑問系で課題を提起する形式でもよい。}

<!-- 以下は任意の項目。不要なら削除してよい。 -->

## Decision Drivers

- {意思決定を左右する要素 1}
- {意思決定を左右する要素 2}

## Considered Options

- a. {選択肢 1}
- b. {選択肢 2}
- c. {選択肢 3}

## Decision Outcome

採用した選択肢: **b**

{選択した理由}

<!-- 以下は任意の項目。不要なら削除してよい。 -->

### Consequences

- Good: {肯定的な影響}
- Bad: {否定的な影響やトレードオフ}

<!-- 以下は任意の項目。不要なら削除してよい。 -->

### Confirmation

{意思決定の内容が正しく実装・遵守されているかを検証する方法を記述する。自動テスト、CI のチェック、静的検査ルールなど。}

<!-- 以下は任意の項目。不要なら削除してよい。 -->

## Pros and Cons of the Options

### a. {選択肢 1}

- Good: {利点}
- Neutral: {どちらとも言えない点}
- Bad: {欠点}

### b. {選択肢 2}

- Good: {利点}
- Bad: {欠点}

<!-- 以下は任意の項目。不要なら削除してよい。 -->

## More Information

{意思決定の根拠になるデータ、見直す条件、関連する ADR や資料へのリンクなど}
