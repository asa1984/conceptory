---
type: DocumentType
title: Item
description: 参照、format、パターンを使う type。
tags:
  - contract
generated:
  by: human:tester
  at: 2026-12-07T00:00:00+09:00
x-conceptory-defines: Item
x-conceptory-schema:
  required: [size]
  properties:
    size:
      $ref: "#/$defs/size"
    since:
      type: string
      format: date
  $defs:
    size:
      type: integer
      minimum: 1
---

# Item
