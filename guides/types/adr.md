---
type: DocumentType
title: ADR
description: アーキテクチャに関わる意思決定を、検討した選択肢と決定の理由とともに記録する文書。
tags:
  - adr
  - madr
generated:
  by: claude-code/claude-opus-5-5
  at: 2026-11-29T17:30:00+09:00
x-conceptory-defines: ADR
x-conceptory-schema:
  required: [title, description, tags, generated]
  dependentRequired:
    status: [superseded_by]
---

# ADR

ADR（Architecture Decision Record）は、複数の選択肢から1つを選んだ意思決定を、検討した選択肢とその利点と欠点、選んだ理由とともに記録する。形式は MADR 4.0 の full template を基にしている。

## テンプレート

```markdown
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
```

## 書き方

ADR は `docs/adr/` に `NNNN-title-with-dashes.md` という名前で置く。番号は 0000 から振り、title は英小文字とハイフンで書く。テンプレートのうち任意とされている節は、不要なら削除してよい。

リポジトリにある ADR は、`status: deprecated` を持たない限り有効な決定である。提案中の決定は PR 上で議論し、採用されたものだけを merge するので、`status` に `draft` は書かない。決定を廃止するときは、廃止の決定そのものを新しい ADR として記録し、古い ADR に `status: deprecated` と、新しい ADR を指す `superseded_by` を書く。古い ADR の本文は書き換えないので、廃止の理由は新しい ADR の側に残る。決定の一部だけを置き換える場合は、古い ADR を廃止せず、新しい ADR の `description` の冒頭にどの ADR のどの部分を置き換えるかを書く。
