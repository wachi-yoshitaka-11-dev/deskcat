//! 起動時に1回、5 Vを読む分圧の点（`ADC-5V`、GPIO33）を読み、分圧が板に入っているかをlogへ出す。
//!
//! 判定は`deskcat_core::divider_check`が持つ。**合格でなくても、logへ出すだけで続ける。**上限を超える電圧はUSBを挿した時に入っていて、
//! 初期化を止めても下がらない。下げるにはUSBを抜くしかない。
//!
//! `ADC-3V3`（GPIO36）も読んでlogに残すが、判定には使わない。

use deskcat_core::divider_check::{judge, millivolts, Fault, Reading, Readings, Unclear, Verdict};
use deskcat_pulled_adc::PulledAdc;
use esp_idf_svc::hal::adc::attenuation::DB_12;
use esp_idf_svc::hal::adc::oneshot::config::{AdcChannelConfig, Calibration};
use esp_idf_svc::hal::adc::oneshot::{AdcChannelDriver, AdcDriver};
use esp_idf_svc::hal::adc::{AdcChannel, ADC1, ADCU1};
use esp_idf_svc::hal::delay::FreeRtos;
use esp_idf_svc::hal::gpio::{Gpio33, Gpio36, Pull};
use esp_idf_svc::sys::EspError;

/// 1つの読みで平均する回数。
const SAMPLES: u16 = 16;

/// 引く抵抗を切り替えてから読むまでの時間（ms）。
const SETTLE_MS: u32 = 2;

/// 読んで判定し、logへ出す。
pub fn run(adc1: ADC1<'_>, five_volt: Gpio33<'_>, three_volt: Gpio36<'_>) {
    let adc = AdcDriver::new(adc1)
        .inspect_err(|err| log::error!("divider_read_failed stage=adc error={err}"))
        .ok();
    let config = AdcChannelConfig {
        attenuation: DB_12,
        calibration: Calibration::Line,
        ..Default::default()
    };
    let readings = adc
        .as_ref()
        .map_or(NOTHING_READ, |adc| read_five_volt(adc, five_volt, &config));
    log_verdict(judge(readings));

    if let Some(adc) = &adc {
        let reading = AdcChannelDriver::new(adc, three_volt, &config)
            .and_then(|mut channel| average(&mut channel));
        log_reading("adc_3v3", "none", reading);
    }
}

const NOTHING_READ: Readings = Readings {
    open: None,
    down: None,
    up: None,
};

fn read_five_volt(
    adc: &AdcDriver<'_, ADCU1>,
    pin: Gpio33<'_>,
    config: &AdcChannelConfig,
) -> Readings {
    let mut channel = match PulledAdc::new(adc, pin, config) {
        Ok(channel) => channel,
        Err(err) => {
            log::error!("divider_read_failed stage=adc_5v error={err}");
            return NOTHING_READ;
        }
    };
    let mut read = |name: &str, pull| {
        let (reading, released) = channel.with_pull(pull, average);
        if let Err(err) = released {
            log::error!("divider_pull_release_failed pull={name} error={err}");
        }
        log_reading("adc_5v", name, reading)
    };
    Readings {
        open: read("none", Pull::Floating),
        down: read("gnd", Pull::Down),
        up: read("3v3", Pull::Up),
    }
}

/// 落ち着くのを待ち、[`SAMPLES`]回の平均を読む。
fn average<'d, C>(
    channel: &mut AdcChannelDriver<'d, C, &AdcDriver<'d, ADCU1>>,
) -> Result<Reading, EspError>
where
    C: AdcChannel<AdcUnit = ADCU1>,
{
    FreeRtos::delay_ms(SETTLE_MS);
    let mut sum = 0;
    for _ in 0..SAMPLES {
        sum += channel.read_raw()?; // 12 bitを16回足しても、u16に収まる。
    }
    let raw = sum / SAMPLES;
    let mv = millivolts(raw, |raw| channel.raw_to_mv(raw).ok());
    Ok(Reading { raw, mv })
}

fn log_reading(name: &str, pull: &str, reading: Result<Reading, EspError>) -> Option<Reading> {
    match reading {
        Ok(reading) => {
            let Reading { raw, mv } = reading;
            match mv {
                Some(mv) => log::info!("divider_read name={name} pull={pull} raw={raw} mv={mv}"),
                None => log::warn!("divider_read name={name} pull={pull} raw={raw} mv=failed"),
            }
            Some(reading)
        }
        Err(err) => {
            log::error!("divider_read_failed stage={name} pull={pull} error={err}");
            None
        }
    }
}

fn log_verdict(verdict: Verdict) {
    match verdict {
        Verdict::Pass => log::info!("divider_check result=pass"),
        Verdict::Fail(fault) => {
            let wiring = "5 Vを読む線と抵抗が、配線表のとおりでない";
            let (reason, cause) = match fault {
                Fault::OverRange => ("over_range", wiring),
                Fault::NoSource => ("no_source", wiring),
                Fault::Disconnected => ("disconnected", wiring),
                // 正しい分圧でも、内部の引く抵抗が仮の幅の外なら、ここに来る。
                Fault::OutOfBand => (
                    "out_of_band",
                    "配線の誤りか、内部の引く抵抗が仮の幅の外。3つの読みで見分ける",
                ),
            };
            log::error!("divider_check result=fail reason={reason} (USBを抜く。{cause})");
        }
        Verdict::Unclear(Unclear::ReadFailed) => {
            log::error!("divider_check result=read_failed (合格ではない)");
        }
        Verdict::Unclear(Unclear::BadConversion) => {
            log::warn!("divider_check result=unclear reason=bad_conversion (合格ではない)");
        }
    }
}
