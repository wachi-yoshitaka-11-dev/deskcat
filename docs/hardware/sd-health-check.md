# microSD（SD-01）health check記録

> 状態: 実施済み（2026-08-12の`f3`による検査、2026-08-13のraw device試験）
> 判定: `Partial`
> 対象: [hardware-bom.md](hardware-bom.md) の `SD-01`（Samsung EVO Plus microSDHC 32GB、`U1`表示）
> 追跡: [#114](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/114)

`SD-01`はRaspberry Piのbootとstorageに使う。Pi へ書き込む前の健全性の確かめの記録である。
検査のcommand、出力の全文、register の生の値は[縮める前の版](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/59283d8a09606a87664814f334f9cc5a7ba4c280/docs/hardware/sd-health-check.md)にある。

## 判定

①②⑤は基準を満たしたが、③は判定不能で、④は取得手段が無い。

| # | 観点 | 基準 | 実測 | 判定 |
|---|---|---|---|---|
| ① | 容量詐称（偽造品の検出） | `f3read`の`Data LOST`が0 sector | 0 sector（`Corrupted`／`Slightly changed`／`Overwritten`とも0） | **合格** |
| ② | 読み書きの通し確認 | 書込み総量と`Data OK`が一致 | 30 file・29.80 GiB・62,488,704 sectorが一致 | **合格** |
| ③ | 速度がClass表示と矛盾しないか | `f3write`の平均書込み速度が10 MB/s以上（`U1`の定義値） | 書込み**6.11 MB/s**・読出し19.15 MB/s（raw device直接では**7.4 MB/s**・20.3 MB/s） | **判定不能（測定条件外）** |
| ④ | SMART相当の情報 | 取得手段の有無を確認 | **この個体には手段が存在しない**（SD Expressではないため） | 確認済み |
| ⑤ | 識別情報 | 現物printと矛盾しない | `32`／`microSDHC`／`U1`はregisterと一致。**`Samsung`だけは未裏付け** | **合格（1項目のみ未裏付け）** |

**「偽造品ではない」とは書かない。**見たのは`f3write`が書いたfile systemの空き領域（29.80 GiB）だけであり、
**metadata領域と予約領域は検査していない。**

③が判定不能なのは、cardが申告するClass 10（High Speed Modeの40 MHz）と`U1`（UHS-I／UHS-II bus mode）の、どちらの測定条件も満たしていないためである
（hostは`sd high-speed`・33 MHz・3.30 V signaling）。**「cardの劣化・不良」とも「cardは仕様どおり」とも結論しない。**
速度は`SD-01`の用途を何もblockしないため、③の追跡は打ち切った。

## 確認していないこと

- **PiへのOS imageの書き込み、Piでのbootと動作、PiのSD host controllerとの組合せでの互換性・速度。**
  測定はx86_64のUbuntu host（内蔵SDHCI、`f3` 8.0、FAT32の単一partition）で行った。**「Piのbootに使ってよい」という判断は、この記録だけでは下せない**
- literalな全セクタの読み書き、耐久性（寿命）、書込み速度の各要因（card・host controller・file system）の寄与率
- `manfid`＝`0x1b`がSamsungであること（社名との対応表が公開されていない。追跡は打ち切った）。**メーカー表示の正は現物printである**
- hostのUHS-I対応の可否

## 識別情報（⑤）

`/sys/block/mmcblk0/device/`から読み、[Part 1 Physical Layer Simplified Specification Version 9.10](https://www.sdcard.org/downloads/pls/)（2023-12-01）と照合した。

- `manfid` `0x00001b`、`oemid` `0x534d`（`"SM"`）、`name` `EB1QT`、`date` `07/2018`
- `csd`はCSD Version 2.0（Table 5-3。容量と併せてSDHC）、`scr`はPhysical Layer Specification Version 3.0X（Table 5-19）
- `ssr`はClass 10（Table 4-45）、`U1`（Table 4-52）、`AU_SIZE` 4 MB（Table 4-47）

**`serial`と、それを含む`cid`は記録しない**（[Version Record Template](../toolchains/version-record-template.md)が個体を識別する値を禁じている）。
