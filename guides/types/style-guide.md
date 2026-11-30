---
type: DocumentType
title: StyleGuide
description: 文章の書き方などの規約を定める文書。避ける語を frontmatter に列挙できる。
tags:
  - writing
generated:
  by: claude-code/claude-opus-5-5
  at: 2026-11-29T17:30:00+09:00
x-conceptory-defines: StyleGuide
x-conceptory-schema:
  required: [title, description, tags, generated]
  properties:
    x-conceptory-vocabulary:
      description: 避ける語の一覧。conceptory okf vocabulary が textlint-rule-preset-ai-words-ja の辞書を生成する
      type: array
      items:
        type: object
        required: [avoid, prefer]
        properties:
          avoid:
            description: 避ける語。tokens がなければ基本形として照合し、あれば検査結果の表示に使う
            type: string
            minLength: 1
          prefer:
            description: 代わりに使う語
            type: array
            minItems: 1
            items: { type: string, minLength: 1 }
          pos:
            description: 一致させる品詞（kuromoji の pos）
            type: string
            minLength: 1
          pos-detail:
            description: 一致させる品詞細分類（kuromoji の pos_detail_1）
            type: string
            minLength: 1
          tokens:
            description: 複数の語にまたがる表現を照合するときのトークンの並び。kuromoji で分割したトークンと先頭から順に照合する
            type: array
            minItems: 1
            items:
              type: object
              anyOf:
                - required: [surface]
                - required: [base]
              properties:
                surface:
                  description: 一致させる表層形（kuromoji の surface_form）
                  type: string
                  minLength: 1
                base:
                  description: 一致させる基本形（kuromoji の basic_form）
                  type: string
                  minLength: 1
                pos:
                  description: 一致させる品詞（kuromoji の pos）
                  type: string
                  minLength: 1
                pos-detail:
                  description: 一致させる品詞細分類（kuromoji の pos_detail_1）
                  type: string
                  minLength: 1
              additionalProperties: false
        additionalProperties: false
        not:
          description: tokens を書くときは、品詞もトークンごとに書く
          anyOf:
            - required: [tokens, pos]
            - required: [tokens, pos-detail]
---

# StyleGuide

スタイルガイドは、文章の書き方などの規約を定める。人間とコーディングエージェントの両方が読み、skill はスタイルガイドを書き写さずに参照する。

## テンプレート

```markdown
---
type: StyleGuide
title: "{規約の対象を表すタイトル}"
description: "{何についての規約を定めるかを一文で書く}"
tags:
  - "{タグ}"
generated:
  by: "{作成者またはコーディングエージェント名}"
  at: "{YYYY-MM-DDThh:mm:ss+09:00}"
# 文脈に関係なく避ける語があるときに限り書く。
# x-conceptory-vocabulary:
#   - avoid: "{避ける語の基本形}"
#     prefer:
#       - "{代わりに使う語}"
#     pos: "{品詞。省略してもよい}"
---

# {規約の対象を表すタイトル}

{規約を節に分けて書く。各規約には、従う理由と、従った例と従っていない例を添える。}
```

## 書き方

`x-conceptory-vocabulary` には、文脈に関係なく避ける語だけを書く。各項目には避ける語の基本形を `avoid` に、代わりに使う語を `prefer` に書き、ほかの品詞の同じ語まで指摘しないように、必要なら品詞を `pos` と `pos-detail` で絞り込む。複数の語にまたがる表現は、`tokens` にトークンの並びとして書く。文脈によって正しくも誤りにもなる語は、静的な検査では誤った指摘が増えるので、ここには書かずに本文の規約として書く。
