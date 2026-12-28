//! 前の起動がどう終わったかで、servoを動かしてよいかを決める。
//!
//! 電圧の低下やpanicで再起動した後に、Piがつなぎ直して動きを送っても、同じ原因で落ち続けないようにする。
//!
//! **電圧が、power-on resetがかかる所まで下がった場合は見分けられない。**ふだんの起動と同じ`power_on`になる。
//! どこまで下がるとそうなるかは、確かめていない。

/// servoを動かしてよい、ただ1つのreset reason（`boot`の`reset_reason`と同じ名前）。
///
/// ESP32では、電源を入れたときと、`EN`のreset（書き込みの後と、serial portを開いたときを含む）がこれになる
/// （ESP-IDF v5.5.3 `esp_system/port/soc/esp32/reset_reason.c`の`RESET_REASON_CHIP_POWER_ON`）。
const POWER_ON: &str = "power_on";

/// このreset reasonの起動で、servoを動かしてよいか。**知らない名前は動かさない。**
#[must_use]
pub fn may_drive_after_reset(reset_reason: &str) -> bool {
    reset_reason == POWER_ON
}
