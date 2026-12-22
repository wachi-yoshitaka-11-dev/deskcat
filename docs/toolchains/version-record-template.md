# 開発環境Version Record

## 記録template

```text
Record ID:
Date:
Machine profile:
Operator role:
Repository commit:
Working tree clean: yes / no

OS name / version:
CPU architecture / userspace:
Container / VM / native:

Rustup:
Rust channel / compiler:
Rust host / target:
Cargo:
rustfmt / Clippy:
Linker:

ESP32 only:
  Physical board:
  Module marking:
  Board revision:
  espup version:
  cargo-generate version:
  ldproxy version:
  espflash version:
  ESP-IDF version:
  ESP-IDF source/commit:
  ESP-IDF tools location mode:
  IDF_PATH present: yes / no
  IDF_TOOLS_PATH present: yes / no
  Template repository:
  Template commit:
  sdkconfig/defaults identity:
  USB-UART identity:

Raspberry Pi only:
  Board model / revision:
  Kernel architecture:
  libc:
  Memory / storage before build:

Commands run:
Expected result:
Actual result:
Build duration / peak memory / storage delta:
Generated artifact identity:
Log or evidence path:
Known differences from documented profile:
Conclusion:
Next action:
```

## 記録してはいけないもの

- access token、password、秘密鍵
- Wi-Fi SSID と credential
- private repository URL に含まれる credential
- 個人名、端末名、ユーザー名
- IP address、MAC address、machine ID
- 個人の絶対 path（log の home directory の path は `<home>` などへ置き換える）
- 公開不要な USB serial number
- `.env` の内容

## 判定

結果は次の4つのどれかで結論づける。

- `Verified`: 記録した profile の必須 command が成功した
- `Partial`: 一部だけ成功し、未実行の項目がある
- `Failed`: 再現できる失敗の証拠がある
- `Incompatible`: support の条件または target が一致しない

未実行の項目が1つでも残るなら `Partial` にし、何が未達かを記録に書く。範囲は `Conclusion` へ書いてよいが、判定語は4つのどれかにする。
失敗を手での回避で通したときは、元の失敗と回避の両方を記録する。
