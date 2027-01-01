fn main() {
    // No non-default feature selects the product path. Any non-default Cargo feature except
    // those listed below uses the existing test path, including future features.
    // This cfg is also emitted for clippy's check-cfg validation.
    println!("cargo:rustc-check-cfg=cfg(deskcat_product_mode)");
    println!("cargo:rustc-check-cfg=cfg(deskcat_reads_touch)");
    println!("cargo:rustc-check-cfg=cfg(deskcat_product_led)");
    println!("cargo:rustc-check-cfg=cfg(deskcat_reads_divider)");
    // `no-touch-487`・`link-gap-20`・`led-no-touch-514`・`debug-motion-19`だけは製品経路を外さない（`src/main.rs`のmodule doc「buildの構成」）。
    // `link-gap-20`は受信の間隔をlogへ出すだけで、製品buildと同じ負荷の下で測るためである。
    // `debug-motion-19`は、画面に触れている間は首を動かさない守りを、製品buildと同じに働かせるためである。
    // 今は、4つとも首の値を持たず、首を動かさない（`src/servo_path.rs`の`servo_limits`）。
    let test_mode = std::env::vars_os().any(|(name, _)| {
        name.to_str().is_some_and(|name| {
            name.starts_with("CARGO_FEATURE_")
                && name != "CARGO_FEATURE_DEFAULT"
                && name != "CARGO_FEATURE_NO_TOUCH_487"
                && name != "CARGO_FEATURE_LINK_GAP_20"
                && name != "CARGO_FEATURE_LED_NO_TOUCH_514"
                && name != "CARGO_FEATURE_DEBUG_MOTION_19"
        })
    });
    if !test_mode {
        println!("cargo:rustc-cfg=deskcat_product_mode");
        // 製品経路のうちtouchを読み、LEDを駆動するもの（`no-touch-487`以外）。
        // `link-gap-20`と`debug-motion-19`は触れない（touchもLEDも製品buildのまま）。
        if std::env::var_os("CARGO_FEATURE_NO_TOUCH_487").is_none() {
            println!("cargo:rustc-cfg=deskcat_reads_touch");
            println!("cargo:rustc-cfg=deskcat_product_led");
        } else if std::env::var_os("CARGO_FEATURE_LED_NO_TOUCH_514").is_some() {
            // `led-no-touch-514`は、touchを読まない製品buildにLEDだけを戻す（`src/main.rs`のmodule doc「buildの構成」）。
            println!("cargo:rustc-cfg=deskcat_product_led");
        }
    }

    // 分圧を起動時に読むbuild。製品経路と、`bringup-i2c-15-16`だけを付けたbuildである（ほかのfeatureと併せると読まない）。
    let only_i2c_bringup = std::env::var_os("CARGO_FEATURE_BRINGUP_I2C_15_16").is_some()
        && !std::env::vars_os().any(|(name, _)| {
            name.to_str().is_some_and(|name| {
                name.starts_with("CARGO_FEATURE_")
                    && name != "CARGO_FEATURE_DEFAULT"
                    && name != "CARGO_FEATURE_BRINGUP_I2C_15_16"
            })
        });
    if !test_mode || only_i2c_bringup {
        println!("cargo:rustc-cfg=deskcat_reads_divider");
    }

    // `IDF_PATH`があると、依存の`esp-idf-sys`が`.cargo/config.toml`の`ESP_IDF_VERSION`のpinを破棄し、
    // 記録と違うESP-IDFで黙ってbuildが通る。managed installが前提で`[env]`では固定できないため、ここで止める。
    // 指す先が実在しないか空文字なら、先に走る`esp-idf-sys`がbuildを止める。
    let allow_external = "DESKCAT_ALLOW_EXTERNAL_IDF_PATH";

    // 環境変数の変化でbuild scriptを再実行させる。これが無いと、`IDF_PATH`を設定した
    // 後の再buildでcacheが使われ、guardが評価されない。
    println!("cargo:rerun-if-env-changed=IDF_PATH");
    println!("cargo:rerun-if-env-changed={allow_external}");

    // 空文字は未設定として扱う。
    let external = std::env::var("IDF_PATH")
        .ok()
        .filter(|p| !p.trim().is_empty());

    if let Some(path) = external {
        // 値が`1`のときだけ通す。存在だけを見ると`=0`や`=false`でも通ってしまい、
        // 「無効にしたつもり」の設定が外部SDKでのbuildを許してしまう。
        let allowed = std::env::var(allow_external).is_ok_and(|v| v == "1");
        assert!(
            allowed,
            "IDF_PATH is set to {path}. It overrides the ESP_IDF_VERSION pinned in .cargo/config.toml, so this build would not match the recorded toolchain. Unset IDF_PATH, or set {allow_external}=1 (exactly \"1\") and record the override in a Version Record."
        );
        // 意図した外部SDKでも黙って通さない。build logへ残す。Version Recordへは
        // 上書きしたことと、使ったESP-IDFの版とcommitを書く。`IDF_PATH`の値が載る行は貼らない。
        println!("cargo:warning=IDF_PATH={path} overrides the pinned ESP-IDF. Record this override and the ESP-IDF version and commit in the Version Record. Do not paste this line: it contains a local path.");
    }

    embuild::espidf::sysenv::output();
}
