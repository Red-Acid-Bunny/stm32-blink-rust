#![no_std]
#![no_main]

use panic_halt as _;

use cortex_m_rt::entry;
use stm32f4xx_hal::{
    prelude::*,
    serial::{Config, Serial},
};

/// Задержка между итерациями цикла (мс)
const DELAY_MS: u32 = 500;

/// Преобразует целое число со знаком в ASCII-байты.
fn int_to_ascii(mut num: i32, buf: &mut [u8; 16]) -> usize {
    let mut digits = [0u8; 16];
    let mut i = 0;

    let negative = num < 0;
    if negative {
        num = -num;
    }

    if num == 0 {
        buf[0] = b'0';
        return 1;
    }

    while num > 0 {
        digits[i] = b'0' + (num % 10) as u8;
        num /= 10;
        i += 1;
    }

    let mut pos = 0;
    if negative {
        buf[pos] = b'-';
        pos += 1;
    }

    for k in (0..i).rev() {
        buf[pos] = digits[k];
        pos += 1;
    }

    pos
}

#[entry]
fn main() -> ! {
    let dp = stm32f4xx_hal::pac::Peripherals::take().unwrap();

    // Дефолтные часы: HSI 16 МГц — самый безопасный вариант
    let rcc = dp.RCC.constrain();
    let clocks = rcc.cfgr.freeze();

    // ── GPIO: LED на PA5 ────────────────────────────────────────────────
    let gpioa = dp.GPIOA.split();
    let mut led = gpioa.pa5.into_push_pull_output();

    // ── UART: USART1 на PA9/PA10, AF7 ──────────────────────────────────
    let tx_pin = gpioa.pa2.into_alternate::<7>();
    let rx_pin = gpioa.pa3.into_alternate::<7>();

    let serial = Serial::new(
        dp.USART2,
        (tx_pin, rx_pin),
        Config::default().baudrate(115_200.bps()),
        &clocks,
    )
    .unwrap();

    let (mut tx, _rx) = serial.split();

    // ── Основной цикл ───────────────────────────────────────────────────
    let mut cnt: i32 = 0;
    let mut delay = dp.TIM1.delay_ms(&clocks);

    loop {
        led.toggle();

        let mut buf = [0u8; 16];
        let len = int_to_ascii(cnt, &mut buf);

        for &byte in &buf[..len] {
            nb::block!(tx.write(byte)).unwrap();
        }
        nb::block!(tx.write(b'\r')).unwrap();
        nb::block!(tx.write(b'\n')).unwrap();

        cnt -= 1;

        delay.delay_ms(DELAY_MS);
    }
}
