---
type: DocumentType
title: Note
description: サンプルのメモ。
tags:
  - sample
generated:
  by: human:tester
  at: 2026-11-29T00:00:00+09:00
x-conceptory-defines: Note
x-conceptory-schema:
  required: [title]
  properties:
    priority:
      $ref: "#/$defs/priority"
  $defs:
    priority:
      type: integer
      minimum: 1
---

# Note

## テンプレート

```markdown
---
type: Note
title: "{タイトル}"
---
```

## 書き方

メモを書く。
