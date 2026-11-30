---
type: DocumentType
title: DocumentType
description: 文書の type を定義する文書。frontmatter に type のスキーマを書き、本文にテンプレートと書き方を書く。
tags:
  - okf
generated:
  by: claude-code/claude-opus-5-5
  at: 2026-11-29T17:30:00+09:00
x-conceptory-defines: DocumentType
x-conceptory-schema:
  required: [title, description, tags, generated, x-conceptory-defines, x-conceptory-schema]
  properties:
    x-conceptory-defines:
      description: この文書が定義する type の値
      type: string
      minLength: 1
    x-conceptory-schema:
      description: この type の frontmatter が満たす JSON Schema（draft 2020-12）
      type: object
---

# DocumentType

`type: DocumentType` の文書は、OKF の文書の type を1つ定義する。frontmatter には type の値とスキーマを書き、本文にはその type の文書のテンプレートと書き方を書く。

## テンプレート

```markdown
---
type: DocumentType
title: "{type の名前}"
description: "{この type の文書が何を記録するかを一文で書く}"
tags:
  - "{タグ}"
generated:
  by: "{作成者またはコーディングエージェント名}"
  at: "{YYYY-MM-DDThh:mm:ss+09:00}"
x-conceptory-defines: "{type の値}"
x-conceptory-schema:
  required: [title, description, tags]
  properties: {}
---

# {type の名前}

{この type の文書が何を記録するか、どのような場合に書くかを説明する。}

## テンプレート

{この type の文書のテンプレートを、frontmatter を含めて Markdown のコードブロックに書く。}

## 書き方

{置き場所、ファイル名、節ごとに書く内容など、テンプレートだけでは伝わらない方針を書く。}
```

## 書き方

文書の type を定義する文書は、その type を使う OKF bundle の `types/` に、type の値をケバブケースにした名前で置く。たとえば `Design` を定義する文書は `types/design.md` とする。conceptory CLI は OKF bundle のすべての `type: DocumentType` の文書から type の定義を集めるので、置き場所によって定義の効力は変わらない。ADR、StyleGuide、DocumentType の定義は conceptory CLI に組み込まれており、各 OKF bundle に置かなくても使える。同じ type を OKF bundle の中で定義すると、組み込みの定義より優先される。

`x-conceptory-defines` には、この文書が定義する type の値を書く。文書の `type` がこの値と一致するときに、その文書を検査する。大文字と小文字や空白の違いは区別する。

`x-conceptory-schema` には、この type の frontmatter が満たす JSON Schema（draft 2020-12）を書く。ただし、すべての type に共通する規約（`title` や `tags` の形、`status` と `superseded_by`、`x-conceptory-terms` など）と、`type` がこの値であることは conceptory CLI が加えるので、スキーマには type に固有の規約だけを書く。frontmatter にはスキーマと共通の規約が定めるキーしか書けないが、`x-` で始まり `x-conceptory-` で始まらないキーは、ほかのツールが加えたキーとみなして受け入れる。未知のキーを拒否する規則も conceptory CLI が加えるので、スキーマに `additionalProperties` や `unevaluatedProperties` を書かない。書くと、共通の規約が定めるキーや拡張キーまで拒否される。

本文には、`## テンプレート` の節にこの type の文書のテンプレートを書き、`## 書き方` の節にテンプレートだけでは伝わらない方針を書く。テンプレートは frontmatter を含めて Markdown のコードブロックに書き、書き手はそれを複製して文書を書き始める。
