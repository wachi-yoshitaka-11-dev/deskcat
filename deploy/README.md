# 配置・運用

Pi用のservice（`systemd/deskcatd.service`、`systemd/deskcatd.env.example`）を置く。
**「導入」と「電源を入れる順序と、failedからの戻し」の手順は、2026-10-12にPi Zero Wで1回行った内容の記録であり、検証済みコマンドではない**（観察は[EXP-024](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md)）。

## 導入（Pi上）

Piの給電は[hardware-bom.md](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/develop/docs/hardware/hardware-bom.md)の`PSU-PI-A-02`である。
**ESP32側の信号線の端を外した状態で行う**（[gpio-assignment.md](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/develop/docs/hardware/gpio-assignment.md)の`信号線をつないでよい条件`の条件2）。

1. 対象のcommitの`apps/`、`crates/`、`Cargo.toml`、`Cargo.lock`を、Piの新しいdirへ展開する（`git archive`をsshで流す）。
2. そのdirで`cargo build --locked -p deskcatd`（debug）。非対話のsshでは、先に`. ~/.cargo/env`が要る。
3. 専用ユーザーが無ければ作る：`sudo useradd --system --no-create-home --shell /usr/sbin/nologin deskcatd`
4. `sudo install -m 0755 <build先>/target/debug/deskcatd /usr/local/bin/deskcatd`
5. `sudo install -d -m 0755 /etc/deskcatd`の後、`/etc/deskcatd/deskcatd.env`に`DESKCATD_PORT=/dev/serial0`と`DESKCATD_BAUD=115200`を書く。実機で通信できた値である。**portは確定値ではない**（baudの正本はProtocolの「Transport」）。リポジトリの`deskcatd.env.example`は空のままにする。
6. unitをPiの`/tmp/deskcatd.service`へ`scp`で送り、`sudo install -m 0644 /tmp/deskcatd.service /etc/systemd/system/deskcatd.service`
7. `sudo systemctl daemon-reload`と`sudo systemctl enable deskcatd`。**startはしない。**

## 電源を入れる順序と、failedからの戻し

- 信号線は、PiとESP32の両方に電源が入っている間だけつなぐ。入れるときは両方を入れてからつなぎ、切るときは先にESP32側の端を外す（`信号線をつないでよい条件`の条件2）。
- **`enable`すると、Piの起動で`deskcatd`が始まる。**ESP32とつながらない間は再起動を繰り返し、`failed`になる（実施では約4分）。
- `failed`からの戻し：ESP32側の端を挿した後、`sudo systemctl reset-failed deskcatd`と`sudo systemctl restart deskcatd`。**`active`は、sessionの確立を示さない。**
- 止めるとき：`sudo systemctl stop deskcatd`の後、ESP32側の端を外してから、電源を切る。`stop`しても`enabled`のままなので、止めたままにするなら`disable`が要る（未実施）。

## Pi linkのportを開くもの

- **Pi linkのport（`DESKCATD_PORT`）を、`screen`・`minicom`などの端末programで開かない。**Piの書き手が2つあると、ESP32が古い行を新しいsessionとして受けうる（`docs/protocol/esp32-pi-protocol.md`の§3.1）。
- 診断の実行体（`serial_link`・`show_text_probe`・`scripts/link_stress.py`）は、`sudo systemctl stop deskcatd`の後に使う。止めないと、後の側はlockが取れない。それが`deskcatd`なら、再起動を繰り返し、やがて`failed`になる。`pi_uart_open`のlogより前に送った物はESP32に届かない。

## 独り言とクラウドの有効化

既定のunitは、独り言もクラウド（`--cloud-speech`）も起動しない。**unitに`--cloud-speech`を足して運転した記録は無い。**次の順に行う。

1. 表示の実機確認の後、`ExecStart`にローカル独り言の2引数（`--speech-min-interval-ms`、`--speech-duration-ms`）を足す。
2. 次をすべて人間が確認した後だけ、`--cloud-speech`を足す（[#915](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/915)）：Pi Zero W上で`deskcatd`とHTTPSが動くこと、[#23](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/23)のローカル独り言を表示できること、非DefaultのAnthropic Workspaceに月額`$2`の上限が設定され、専用キーがそのWorkspaceだけで使えること。

キーの扱い：

- 元のキーは、Piの`/etc/deskcatd/anthropic-api-key`へroot所有・mode `0600`で置く。
- **キーの値を、unit、環境file、CLI引数、log、repository、IssueやPRに書かない。**
- 漏洩が疑われる場合は、クラウド経路を無効にし、その専用キーをAnthropic側で失効させて、Workspaceの使用量を確認する。再発行後も、Workspaceのscopeと月額上限を確認してからPiへ置き直す。

## 未確認

- update（新しいbuildへの入れ替え）の手順
- logとrestartの方針（unitの値以外）、`failed`の自動の復帰が要るか
- `deskcatd`の長時間の運転と、`systemd/deskcatd.service`のコメントに在る物（同時に電源を入れたときの自動接続、根拠の無い暫定の値）

実行file、path、実行user、service動作が確定する前に、install・update用のscriptを作成しない。
