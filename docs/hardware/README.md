# ハードウェア文書

このディレクトリは、softwareとfirmwareが必要とするハードウェア情報の正式な定義元である。

正式文書:

- `hardware-bom.md`
- `gpio-assignment.md`
- `power-budget.md`
- `servo-safety-limits.md`
- `sensor-datasheet-notes.md`
- `sd-health-check.md`
- `enclosure-and-neck.md`（#34 の設計案。方式は選定済み。現物適合は未了）
- `led-514-demo.md`（#514 の LED デモ回路案。実機での点灯試験の観察は [experiment-log.md](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-025-追加ledの点灯試験赤だけ白だけ両方) の EXP-025）
- `tbd-register.md`（未確定項目と解決状況の正本）

正確な部品型番、公式資料、記録済み実測値だけを使用する。不明値は`TBD`とする。

文書とコードが`EXP-001`〜`EXP-073`の番号で指す実験の元の記録は、[実験記録（固定した版）](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md)にある。今の値の根拠になる要点（値、測り方、日付）は、上の正式文書が持つ。

top-levelの`hardware/`は、回路図、PCB source、機構CADなど、version管理する設計sourceが存在する場合に使用する。
