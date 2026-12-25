# ブレッドボードの組み直し配置（#512）

2026-10-31 に組んだ、今のブレッドボードの配置である（[EXP-052](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-052-組み直した3枚の板で初回通電しbringup-led-514のled点灯と導通を取った)。通電前の導通20項目は期待どおり）。
この文書は配線の許可ではない。通電、書き込み、UART の信号線の接続、サーボの駆動は、それぞれの正本の条件と承認に従う。

| file | 中身 |
|---|---|
| [`layout.svg`](layout.svg) | 配置図（3枚の板と、板の外へ出る線）。`../breadboard/layout.svg` はこの写し |
| [`wiring-table.md`](wiring-table.md) | 結線表 |
| [`generate.py`](generate.py) | 配置の正本のデータ。図と結線表をここから生成し、手で直さない。何を検査するかは、同 file の冒頭が持つ |

```bash
python3 -I hardware/breadboard-rebuild/generate.py --check
```

**板の割り当て、穴の位置、線の種類、pull 抵抗を LCD 側の板に置くこと、組み直した直後に抜いておく線は、AI（作業セッション）が設計した。人間の承認は得ていない。**

## 使う板

| ID | 板 | 載せるもの |
|---|---|---|
| B1 | EIC-3901（6穴版） | ESP32、ESP32 の J2 側の pull、3V3／GND の電源列、UART とサーボ信号の直列抵抗、LED 2枝、ADC-5V の分圧 |
| B2 | BB-601（1枚目） | 首を通る LCD の14本の受け口、LCD 側の pull（CS・RST・T_CS・BL） |
| B3 | BB-601（2枚目） | `ENV-01`、`ACCEL-01`、ADC-3V3 の分圧 |

## 配置の決まり

- 硬いジャンパーと抵抗・LED は縦か横の直線だけにし、互いに交差させず、ほかの足の上を通さない。長い距離と板をまたぐ所は柔らかい線にする。
- ESP32 のアンテナの下と近く（9〜11列）は使わない。
- **5 V は、ESP32 の 5V pin から ADC-5V の分圧へ行く S18 だけである。**GPIO33 へは分圧（R11・R12）を通ってだけ届かせ、5 V の列（B1 の下半分の8列）の両隣を空ける。
- **サーボの電源と GND の戻り、Pi の給電、`MEAS-01` の shunt はブレッドボードに載せない**（[power-budget.md](../../docs/hardware/power-budget.md) の`大電流経路にbreadboard接点とジャンパー線を使わない`）。サーボを ESP32 から給電しない。
- LCD の SCK と T_CLK、SDI と T_DIN、SDO と T_DO は、同じ列に挿して共有する（[enclosure-and-neck.md](../../docs/hardware/enclosure-and-neck.md) の`頭と胴の14線`）。

## 値と並びの出所

ESP32 の pin の並びと信号の値は [gpio-assignment.md](../../docs/hardware/gpio-assignment.md)、module の pin は [sensor-datasheet-notes.md](../../docs/hardware/sensor-datasheet-notes.md)、LED の枝は [led-514-demo.md](../../docs/hardware/led-514-demo.md) が持つ。ここには、ほかの正本に無い物だけを置く。

| 何 | 出所 |
|---|---|
| ESP32 の GND の3本（J2-14、J3-1、J3-7）が基板の中で同じ GND であること（検査の前提） | 公式回路図 `ESP32_DevKitc_V4`。**現物の導通は測っていない** |
| ESP32 の上から見た向き（USB を右にすると J3 が上、J2 が下）と寸法（ヘッダー長 48.2 mm、全長 54.4 mm、幅 27.9 mm） | [Espressif ESP32-DevKitC V4 Getting Started Guide](https://docs.espressif.com/projects/esp-idf/en/v5.1/esp32/hw-reference/esp32/get-started-devkitc.html) の寸法図（`esp32-devkitc-dimensions-back.jpg`、sha256 `52d81d696ebdb0c804d30b5d5361f1eaabca886cafc16b14edf48abdc0de02f1`、2026-10-23取得）。向きは、裏から見たこの図からの読みである |
| EIC-3901 の行・列（30行、6×2列、電源1組） | [秋月 112366](https://akizukidenshi.com/catalog/g/g112366/)（2026-10-23取得）。電源列は各6穴×4組（1〜6・9〜14・17〜22・25〜30 列）、L 行側が −、外側が ＋、赤の列は14と17の間を赤い部品でつなぐ（写真の読み。商品ページの「5×4」とは違う） |
| BB-601（17行、5×2列、45×34.5 mm） | [秋月 105155](https://akizukidenshi.com/catalog/g/g105155/)（白の品。2026-10-23取得）。手持ちはスケルトンの品で、同じ型番として扱った |
| `ACCEL-01` の上段の列（CS が INT1 の上、VDD が SDA の上）と2列の間隔（6穴分） | 現物の印字と計測（2026-10-31）。メーカーの資料には無い |
| サーボ信号の直列 330 Ω（R6） | [EXP-028](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-028-sg90の初回のサーボ動作の試み測定用buildジャンパー線の接続2回試みた)。値を [#19](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/19) の作業リスト 1-2 で決めるまで外さない（試しはサーボの文書） |

## 残った `TBD`

- **module の本体の大きさ。**`ENV-01` の本体を板の外へ出す向きで、ピンの名前の順が結線表と同じになるか。`ACCEL-01` の本体が B3 の10・11列（H9・H10）にかかるか。
- **溝の幅と電源列までの距離。**EIC-3901 は写真から、溝が3ピッチ、L 行から − の列が3ピッチ、＋ の列が4ピッチと読んだ（目安）。BB-601 の溝の幅は記録が無く、図は3ピッチで描いた。
- **電源列の導通。**− の列（青）の −28〜−30 が、ほかとつながっていること。−1〜−27 と ＋1〜＋27 は、今の板でつながっていた（2026-10-31、`EXP-052`の導通と、−1 の LED の点灯）。

## 組み直しで気をつけること

- 組み直しは電源を切った状態で行う（ESP32 の USB、Pi、サーボの電源を外す）。初回通電と回路変更後の試験は人間が監視する（[Hardware Safety Policy](../../docs/governance/hardware-safety-policy.md)）。
- 通電の前に、ESP32 の向きを基板の silk で確かめる。J2-1（3V3）が B1 の J 行・12列、J2-19（5V）が J 行・30列、J3-1（GND）が B 行・12列に挿さっていること。逆向き（180度回した向き）に挿すと、H1（3V3）が J3-19（CLK、flash 用）に、H2（GND）が J3-6（GPIO21）につながる。
- 組み直した直後に抜いておく線は、結線表の`組み直した直後`欄にある。挿すのは、それぞれの正本の条件を満たしたときだけである。LED の GPIO の線（S19・S20）は、USB を挿す前に挿し、窓の間は抜き差ししない。
- 配置を変えたら `generate.py` を直し、`配線revision` を試験の Issue へ記録する（図の写しの決まりは [hardware/README.md](../README.md)）。
