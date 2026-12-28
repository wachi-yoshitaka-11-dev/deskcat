// DeskCat 基準電圧の校正: Arduino Uno R3 側の測定 sketch（`HW-TBD-034` 作業2）
//
// ADC は絶対値を返さない。**基準電圧を1としたときの割合**を返す。
// `HW-TBD-028`(b) の判定値は絶対電圧なので、校正しないと照合できない。
// 正本は ../arduino-transient-logger/arduino-transient-logger.ino の頭の `記録係の値と制約` である。
//
// この sketch が出すのは **AV_CC を基準にしたときの各入力の生ADC値**だけである。
// 絶対電圧へ変換するには、AV_CC 自身をデジタルテスター（DT830B）で測った値が要る。
// **換算には、`5V` pin を測った値を代理値として使う。**
//
//     V_INT_estimate = (VBG の生ADC値 / 1024) * AV_CC の代理値
//
// **`5V` pin は `AVCC` pin ではない。**Uno R3 では `AVCC` は `+5V` からフィルタを経る。
// 手元の Uno で測った差は 0.1 mV 未満だった（2026-08-22、EXP-005）。
// `HW-TBD-034` の残りが済むまで、絶対電圧としての合否判定に使わない。
//
// **テスターの確度が校正の精度の上限になる。**それを超える主張をしない。
//
// 一次資料: ATmega48A/PA/88A/PA/168A/PA/328/P Data Sheet `DS40002061B`
//   sha256 b9b9d83cda56a95d999ea8d54fe5a540748ae9020e5e7ae19b913d384ba9320e
//   Table 24-3 `Voltage Reference Selections for ADC`: REFS1:0 = 01 は
//     `AVCC with external capacitor at AREF pin`
//   Table 24-4 `Input Channel Selections`: MUX3:0 = 1110 は `1.1V (VBG)`、1111 は `0V (GND)`
//   §24.7 `ADC Conversion Result`: 単端変換の結果は `ADC = (V_IN * 1024) / V_REF` である。
//     したがって電圧へ戻すときの分母は **1024** であって 1023 ではない。
//     `0x3FF represents the selected reference voltage minus one LSB` もこれと整合する。
//   §24.5.2: `The first ADC conversion result after switching reference voltage source may be
//     inaccurate, and the user is advised to discard this result.`
//   §24.4: `When the bandgap reference voltage is used as input to the ADC, it will take a
//     certain time for the voltage to stabilize. If not stabilized, the first value read after
//     the first conversion may be wrong.`
//
// **AREF pin をテスターで直接測る方法には依らない。**§24.5.2 は VREF を
// `high impedance source` と述べ、`high impedance voltmeter` を要求している。
// DT830B の入力インピーダンスは未取得であり、この要求を満たすか判定できない。
// **付属の取扱説明書にも記載が無いことを 2026-08-21 に確認した。**
// 比率法は AREF へ何も接続しないため、この条件を回避できる。
// （満たさないと断定しているのではなく、判定材料が無いため依存しないという選択である）

#include <Arduino.h>

#ifndef CAL_ADPS
// ADPS2:0。16 MHz で 7 なら ADC clock 125 kHz であり、
// `DS40002061B` §24.4 が最大分解能に要求する 50〜200 kHz の規定内である。
// 校正では速度より確度を採る。
#define CAL_ADPS 7
#endif

// **`ADPS2:0 = 0` は分周比1ではなく2である**（`DS40002061B` Table 24-5。
// 000 と 001 がどちらも分周比2）。したがって 0 を許すと 16 MHz で 8 MHz の
// ADC clock になり、50〜200 kHz を大きく外れる。1..7 に限る。
// transient-logger 側の `LOGGER_ADPS` と同じ扱いにする。
#if (CAL_ADPS < 1) || (CAL_ADPS > 7)
#error "CAL_ADPS must be 1..7 (ADPS=0 selects division by 2, not 1)"
#endif

#ifndef CAL_SAMPLES
#define CAL_SAMPLES 64
#endif

// 入力を切り替えた直後に捨てる変換の数。**この値の妥当性は下の可視化で確認する。**
#ifndef CAL_DISCARD
#define CAL_DISCARD 8
#endif

// 切り替え直後の生値を何個表示するか（捨てる根拠を目で見えるようにする）。
#define CAL_SHOW_SETTLE 10

// REFS1:0 = 01 で AV_CC を基準にする（Table 24-3）。
static const uint8_t REF_AVCC = (1 << REFS0);

static const uint8_t MUX_A0 = 0x00;   // ADC0
static const uint8_t MUX_A1 = 0x01;   // ADC1
static const uint8_t MUX_VBG = 0x0E;  // 1.1V (VBG)
static const uint8_t MUX_GND = 0x0F;  // 0V (GND)

static void adc_begin(void) {
  ADCSRB = 0;
  ADCSRA = (uint8_t)((1 << ADEN) | (CAL_ADPS & 0x07));  // 単発変換。ADATE は立てない。
}

// 単発変換を1回行う。`DS40002061B` §24.5.1 は単発変換では
// 「常に変換開始前に channel を選ぶ」ことを求めており、そのとおりにする。
static uint16_t adc_read_once(uint8_t mux) {
  ADMUX = (uint8_t)(REF_AVCC | (mux & 0x0F));
  ADCSRA |= (uint8_t)(1 << ADSC);
  while (ADCSRA & (1 << ADSC)) {
    // 変換完了を待つ。
  }
  const uint8_t lo = ADCL;  // ADCL を先に読む。
  const uint8_t hi = ADCH;
  return (uint16_t)((uint16_t)hi << 8 | lo);
}

static void show_settle(const char *label, uint8_t mux) {
  // 入力を切り替えた直後の生値を並べる。**捨てる必要があることを値で示す。**
  Serial.print(F("# settle "));
  Serial.print(label);
  Serial.print(F(" :"));
  for (uint8_t i = 0; i < CAL_SHOW_SETTLE; i++) {
    Serial.print(' ');
    Serial.print(adc_read_once(mux));
  }
  Serial.println();
}

static void measure(const char *label, uint8_t mux) {
  for (uint8_t i = 0; i < CAL_DISCARD; i++) {
    (void)adc_read_once(mux);
  }

  uint32_t sum = 0;
  uint16_t lo = 0xFFFF;
  uint16_t hi = 0;
  for (uint16_t i = 0; i < CAL_SAMPLES; i++) {
    const uint16_t v = adc_read_once(mux);
    sum += v;
    if (v < lo) lo = v;
    if (v > hi) hi = v;
  }

  const double mean = (double)sum / (double)CAL_SAMPLES;

  Serial.print(label);
  Serial.print(F("  mux=0x"));
  Serial.print(mux, HEX);
  Serial.print(F(" n="));
  Serial.print((uint16_t)CAL_SAMPLES);
  Serial.print(F(" min="));
  Serial.print(lo);
  Serial.print(F(" max="));
  Serial.print(hi);
  Serial.print(F(" mean="));
  Serial.print(mean, 3);
  Serial.print(F(" ratio="));
  Serial.println(mean / 1024.0, 6);
}

void setup(void) {
  Serial.begin(115200);
  while (!Serial) {
  }
  adc_begin();
}

void loop(void) {
  Serial.println();
  Serial.print(F("# deskcat-vref-calibrate f_cpu="));
  Serial.print((uint32_t)F_CPU);
  Serial.print(F(" adps="));
  Serial.print((uint8_t)CAL_ADPS);
  Serial.print(F(" ref=AVCC discard="));
  Serial.print((uint8_t)CAL_DISCARD);
  Serial.print(F(" n="));
  Serial.println((uint16_t)CAL_SAMPLES);

  // 基準は AV_CC 固定のまま、入力だけを切り替える。
  // §24.5.2 が「基準を切り替えた直後の1変換は捨てる」と述べているのは基準の切替であり、
  // ここでは基準を動かさない。ただし VBG は §24.4 の安定待ちが要るため、
  // 入力切替後の値も捨てて数を記録する。
  show_settle("GND", MUX_GND);
  show_settle("VBG", MUX_VBG);

  measure("GND", MUX_GND);
  measure("VBG", MUX_VBG);
  measure("A0 ", MUX_A0);
  measure("A1 ", MUX_A1);

  // serial 出力は ASCII だけにする。flash を節約し、端末側の encoding に依存しない。
  Serial.println(F("# V_INT_estimate = ratio(VBG) * AVCC_proxy"));
  Serial.println(F("# AVCC_proxy: 5V header pin measured with the DMM (DT830B), 20V range."));
  Serial.println(F("# The 5V pin is NOT the AVCC pin. The difference is not bounded."));
  Serial.println(F("# Therefore this is a proxy-based estimate, not an absolute value."));
  Serial.println(F("# 20V range resolution is 10mV: uncertainty is AT LEAST +/-10mV."));
  Serial.println(F("# Accuracy is not stated by the vendor. Do not claim better."));
  delay(2000);
}
