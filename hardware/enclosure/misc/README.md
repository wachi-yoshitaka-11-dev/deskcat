# 本線の外の部品（#829）

所有者の手元の線が抜けやすいのを直すために刷った部品である。DeskCat の本線の部品ではない。
値は各 `.scad` が持ち、胴の値は [`../params.scad`](../params.scad) から読む。

| file | 何のための部品か |
|---|---|
| [`led-holder.scad`](led-holder.scad) | 前の壁の筒に入れた LED 2本を、後ろから押さえて抜けを止める |
| [`pi-header-block.scad`](pi-header-block.scad) | Pi の 40 pin header に挿した X1〜X3 の口（pin 8・10・39）の抜けを止める。付け外しは[信号線をつないでよい条件](../../../docs/hardware/gpio-assignment.md#信号線をつないでよい条件)に従う |

```sh
openscad -D 'PART="holder"' -o led-holder.stl led-holder.scad
openscad -D 'PART="block"' -o pi-header-block.stl pi-header-block.scad
```
