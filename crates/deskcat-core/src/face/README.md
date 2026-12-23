# 独り言用 k8x12 glyph

## 出所と許諾

- 原作者・出所: Num Kadoma、[k8x12 公式配布ページ](https://littlelimit.net/k8x12.htm)。
- 採用版: 2021-05-05、公式 X11 BDF archive の k8x12.bdf（通常版）。
- 元 archive: [k8x12_bdf_2021-05-05.zip](https://littlelimit.net/arc/k8x12/k8x12_bdf_2021-05-05.zip)。
- SHA-256: 305ab94915ec3c8e1ada08f493ee5bfdd21e2710a97d7c4d4272444d8e18ff40。
- Copyright (C) 2015-2021 Num Kadoma。
- 許諾: 同梱の k8x12.txt と[作者の license](https://littlelimit.net/font.htm)は、商用を含む利用・複製・改変・再配布を無制限に許可し、無保証とする。生成した部分集合もこの条件で再配布できる。
- 保守状況: 採用 archive は 2021-05-05 版に固定し、将来の字形更新は自動追従しない。
- 比較した候補: #23 の[調査コメント](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/23#issuecomment-6115319288)。

## 生成

repository の root で、公式 archive を手元の任意の場所に保存してから実行する。

```bash
python3 scripts/generate_speech_glyphs.py /path/to/k8x12_bdf_2021-05-05.zip
python3 scripts/generate_speech_glyphs.py /path/to/k8x12_bdf_2021-05-05.zip --check
```

入力文字は `apps/deskcatd/src/domain/local_speech.rs` の3文、表示可能な ASCII、JIS X 0208 の非漢字領域（1–8区）と第一水準漢字（16–47区）で、全3,584字である。
script は archive と文字集合の SHA-256 を固定し、違えば生成を止める。
生成先は `crates/deskcat-core/src/face/speech_glyphs.rs` である。元 archive と全文字 font は repository に置かない。

## ESP32 の容量

生成 table は型の上で3,584×16 = 57,344 byteである。2026-10-14 の製品 build（`dev` profile、ESP-IDF v5.5.3）では、22字の版より app image が57,200 byte増えて908,112 byteになり、
factory app partition（1,048,576 byte）の残りは140,464 byteだった。表は flash の `.flash.rodata` に入り、静的 IRAM と DRAM の section は増えていない。
build artifact の静的比較であり、実行時の peak RAM 使用量ではない。条件は[Version Record の #522 追記](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/toolchains/version-records/2026-08-06-esp32-build-linux.md)にある。

## 範囲と未確定事項

- この glyph は独り言の**文字**を表示するための文字データであり、初期 MVP に含めない画像アセットではない。
- 描き方と表情との優先順位は `crates/deskcat-core/src/face/text.rs` と `firmware/esp32/src/face.rs` が持つ。
- 表示の上限は暫定で、[Protocol](../../../../docs/protocol/esp32-pi-protocol.md) の `PROTO-TBD-007` が持つ。表示時間を受理時刻から数えるのも暫定で、最終値と起算点は決めていない。
- 実 LCD での表示は EXP-037 と EXP-046 で観察した（目視は利用者の申告。字形の可読性は判定していない）。受理から描き終わりまでの時間（`accept_to_draw_ms`）は EXP-046 で 612〜709 ms だった。事実の記録であり、上限の根拠にはしない。
