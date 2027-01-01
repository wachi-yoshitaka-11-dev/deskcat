//! `may_drive_after_reset`（前の起動の終わり方で、servoを動かすかを決める）の振る舞い。

use deskcat_core::safety::may_drive_after_reset;

#[test]
fn a_power_on_boot_may_drive_the_servo() {
    assert!(may_drive_after_reset("power_on"));
}

/// firmwareの`reset_reason_str`が返す、`power_on`のほかの名前の全部。
#[test]
fn every_other_reset_reason_keeps_the_servo_off() {
    for reason in [
        "software",
        "external_pin",
        "watchdog",
        "sdio",
        "panic",
        "interrupt_watchdog",
        "unknown",
        "brownout",
        "task_watchdog",
        "deep_sleep",
        "usb_peripheral",
        "jtag",
        "efuse_error",
        "power_glitch",
        "cpu_lockup",
    ] {
        assert!(!may_drive_after_reset(reason), "{reason}");
    }
}

#[test]
fn an_unrecognized_name_keeps_the_servo_off() {
    for reason in ["", "POWER_ON", "power_on ", "poweron"] {
        assert!(!may_drive_after_reset(reason), "{reason:?}");
    }
}
