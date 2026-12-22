# microSD（SD-01）health check記録

> 状態: 実施済み。**`HW-TBD-015`は2026-08-15にcloseした**
> 判定: `Partial`
> 実施日: 2026-08-12（`f3`による検査と識別情報の採取）／2026-08-13（registerの読み方の一次資料照合、raw device試験）
> 対象: [hardware-bom.md](hardware-bom.md) の `SD-01`（Samsung EVO Plus microSDHC 32GB、`U1`表示）
> 追跡: [tbd-register.md](tbd-register.md) の `HW-TBD-015`、[#114](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/114)

`SD-01`はRaspberry Piのbootとstorageに使う。Pi へ書き込む前の健全性の確かめの記録である。
出力の全文と途中の議論は[縮める前の版](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/59283d8a09606a87664814f334f9cc5a7ba4c280/docs/hardware/sd-health-check.md)にある。

## 判定

**`Partial`。**①②⑤は基準を満たしたが、③は判定不能で、④は取得手段が無い。

| # | 観点 | 基準 | 実測 | 判定 |
|---|---|---|---|---|
| ① | 容量詐称（偽造品の検出） | `f3read`の`Data LOST`が0 sector | 0 sector（`Corrupted`／`Slightly changed`／`Overwritten`とも0） | **合格** |
| ② | 読み書きの通し確認 | 書込み総量と`Data OK`が一致 | 30 file・29.80 GiB・62,488,704 sectorが一致 | **合格** |
| ③ | 速度がClass表示と矛盾しないか | `f3write`の平均書込み速度が10 MB/s以上（`U1`の定義値） | **6.11 MB/s**（raw device直接でも**7.4 MB/s**） | **判定不能（測定条件外）** |
| ④ | SMART相当の情報 | 取得手段の有無を確認 | **この個体には手段が存在しない**（SD Expressではないため） | 確認済み |
| ⑤ | 識別情報 | 現物printと矛盾しない | `32`／`microSDHC`／`U1`はregisterと一致。**`Samsung`だけは未裏付け** | **合格（1項目のみ未裏付け）** |

**「偽造品ではない」とは書かない。**見たのは`f3write`が書いたfile systemの空き領域（29.80 GiB）だけであり、
**metadata領域と予約領域は検査していない。**

**①は位置ごとに異なるdataを書く検査でしか検出できない。**`f3write`はこれを満たす。
同一patternを繰り返し書く検査（`badblocks -w`等）は、巻き戻っても照合が通るため①を検出できない。

### ③を判定不能とする理由

cardが申告する2つの規定の、どちらの測定条件も満たしていない。hostは`sd high-speed`・33 MHz・3.30 V signalingである。

| 申告 | 要求性能 | 測定条件 | 出典 |
|---|---|---|---|
| `SPEED_CLASS`＝Class 10 | 10 MB/sec | High Speed Modeで40 MHz | Table 4-61／4-62 |
| `UHS_SPEED_GRADE`＝1 | 10MB/sec and above | UHS-I／UHS-II bus mode | Section 4.13.3、Table 4-52 |

**「cardの劣化・不良」とも「cardは仕様どおり」とも結論しない。**判定するには、40 MHzを超えるHigh Speed Modeか
UHS-I bus modeで駆動できるhostが要る。別のcardを用意しても解決しない。
速度は`SD-01`の用途を何もblockしないため、③の追跡は打ち切った。

## 確認していないこと

- **PiへのOS imageの書き込み、Piでのbootと動作、PiのSD host controllerとの組合せでの互換性・速度。**
  測定はx86_64のUbuntu host上で行った。**「Piのbootに使ってよい」という判断は、この記録だけでは下せない**
- literalな全セクタの読み書き、耐久性（寿命）、書込み速度の各要因（card・host controller・file system）の寄与率
- `manfid`＝`0x1b`がSamsungであること。仕様書もSD-3Cも**MIDと社名の対応表を公開していない**（2026-08-15確認。
  網羅的に探したわけではない）。追跡は打ち切った。**メーカー表示の正は現物printである**
- hostのUHS-I対応の可否。`/sys/kernel/debug/mmc0/caps`／`caps2`はroot権限でも`EPERM`を返し、読めなかった

## 実施環境

Ubuntu 24.04.4 LTS（kernel 7.0.0-28-generic、x86_64、実機）、内蔵SDHCI（Ricoh `1180:E823`、driver sdhci-pci）、`f3` 8.0、coreutils 9.4。
検査用file systemはFAT32の単一partitionである。

## 識別情報（⑤）

`/sys/block/mmcblk0/device/`から読んだ。読み方は[Part 1 Physical Layer Simplified Specification Version 9.10](https://www.sdcard.org/downloads/pls/)（2023-12-01）と照合した。

| 項目 | 値 | 導かれる内容（照合先） |
|---|---|---|
| `type` | `SD` | — |
| `manfid` | `0x00001b` | 社名は未裏付け（上記） |
| `oemid` | `0x534d` | `"SM"`（Section 5.1） |
| `name` | `EB1QT` | — |
| `hwrev`／`fwrev` | `0x3`／`0x0` | — |
| `date` | `07/2018` | — |
| `csd` | `400e00325b590000ee7f7f800a404000` | CSD Version 2.0（Table 5-3）。容量と併せてSDHC |
| `scr` | `02b5800200000000` | Physical Layer Specification Version 3.0X（Table 5-19） |
| `ssr` | `0000000005000000040090000f051c00`（以降すべて0） | Class 10（`SPEED_CLASS`＝`04h`、Table 4-45）、`U1`（`UHS_SPEED_GRADE`＝`1h`、Table 4-52）、`AU_SIZE` 4 MB（`9h`、Table 4-47） |
| `preferred_erase_size` | `4194304`（4 MiB） | `AU_SIZE`と一致 |
| 容量（`lsblk`） | 29.80 GiB | — |

**`serial`と、それを含む`cid`は記録しない**（[Version Record Template](../toolchains/version-record-template.md)が個体を識別する値を禁じている）。

## 速度の実測

| 経路 | 書込み | 読出し |
|---|---|---|
| FAT32経由（`f3write`／`f3read`、2026-08-12） | 6.11 MB/s | 19.15 MB/s |
| raw device直接（`dd`の`O_DIRECT`、先頭2 GiB、2026-08-13） | 7.4 MB/s | 20.3 MB/s |
| 対照card（SanDisk `SU16G`、Class 2、file system経由、2026-08-15） | 5.2〜5.4 MB/s | 8.7 MB/s |

`SD-01`へのfile system経由の書込みは、block sizeを4K〜8Mに変えても5.5〜6.0 MB/sだった（2026-08-15）。
FAT32経由とraw deviceの測定は、I/O方式と対象範囲も異なるため、差をFAT32の寄与率と読まない。

## 同じ検査をするときのcommand

root権限を要するものはhumanが実行した。

```bash
# card識別情報（CID由来field、CSD、SCR、SSR）。root不要
for f in type manfid oemid name hwrev fwrev date scr ssr ocr cid csd preferred_erase_size; do
  printf "%-22s " "$f"; cat "/sys/block/mmcblk0/device/$f"
done
```

```bash
# host側のbus modeとclock、およびcapability register。root必須
sudo sh -c 'for f in /sys/kernel/debug/mmc0/*; do [ -f "$f" ] && echo "--- $f" && cat "$f"; done; echo "=== dmesg ==="; dmesg | grep -i mmc0'
```

**次のcommandは、既存の内容をすべて破壊する。**

```bash
# 検査対象を単一partitionにする（既存内容を破壊する）。root必須
sudo wipefs -a /dev/mmcblk0 && sudo parted -s /dev/mmcblk0 mklabel msdos mkpart primary fat32 1MiB 100% && sudo mkfs.vfat -F 32 -n F3TEST /dev/mmcblk0p1
```

```bash
# mount（polkit経由、root不要）→ 検査 → 後片付け
udisksctl mount -b /dev/mmcblk0p1
f3write /media/<user>/F3TEST/
f3read  /media/<user>/F3TEST/
rm -f /media/<user>/F3TEST/*.h2w && sync
udisksctl unmount -b /dev/mmcblk0p1
```

raw deviceの試験は、partitionとfile systemを破壊する。

**先に`udisksctl unmount -b /dev/mmcblk0p1`でunmountする。mount中のpartitionへraw書込みを行わない。**
後からfile systemのmetadataがcacheから書き戻され、試験範囲を上書きしうるためである。

```bash
sudo sh -c 'echo "=== raw write ==="; dd if=/dev/urandom of=/dev/mmcblk0 bs=1M count=2048 oflag=direct 2>&1 | tail -1; sync; echo 3 > /proc/sys/vm/drop_caches; echo "=== raw read ==="; dd if=/dev/mmcblk0 of=/dev/null bs=1M count=2048 iflag=direct 2>&1 | tail -1'
```

**このcommandは`dd`の失敗を検出できない**（pipelineの終了statusは`tail`のものになる）。
**次に行うときは`set -o pipefail`を付けるか、`dd`の終了statusを直接確認する。これを満たさない測定は、速度の根拠に採らない。**
今回の2行は、どちらも転送量が指定した2 GiBと一致した。

raw deviceの試験の後、cardにはpartition tableもfile systemも無い。**Piで使うにはimageの書き込みかformatが要る。**
