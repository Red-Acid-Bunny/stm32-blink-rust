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

/// Размер буфера для преобразования числа в строку
const ASCII_BUF_SIZE: usize = 16;

/// Преобразует целое число со знаком в ASCII-байты.
/// Возвращает количество записанных байт.
/// Корректно обрабатывает i32::MIN без переполнения.
fn int_to_ascii(mut num: i32, buf: &mut [u8; ASCII_BUF_SIZE]) -> usize {
    let mut digits = [0u8; ASCII_BUF_SIZE];
    let mut i = 0;

    // Особая обработка i32::MIN (-2147483648)
    // Нельзя сделать num = -num, так как это вызовет переполнение
    if num == i32::MIN {
        buf[0] = b'-';
        buf[1] = b'2';
        buf[2] = b'1';
        buf[3] = b'4';
        buf[4] = b'7';
        buf[5] = b'4';
        buf[6] = b'8';
        buf[7] = b'3';
        buf[8] = b'6';
        buf[9] = b'4';
        buf[10] = b'8';
        return 11;
    }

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
    let dp = stm32f4xx_hal::pac::Peripherals::take().expect("Failed to take peripherals");

    // Дефолтные часы: HSI 16 МГц — самый безопасный вариант
    let rcc = dp.RCC.constrain();
    let clocks = rcc.cfgr.freeze();

    // ── GPIO: LED на PA5 ────────────────────────────────────────────────
    let gpioa = dp.GPIOA.split();
    let mut led = gpioa.pa5.into_push_pull_output();

    // ── UART: USART2 на PA2/PA3, AF7 ──────────────────────────────────
    let tx_pin = gpioa.pa2.into_alternate::<7>();
    let rx_pin = gpioa.pa3.into_alternate::<7>();

    let serial = Serial::new(
        dp.USART2,
        (tx_pin, rx_pin),
        Config::default().baudrate(115_200.bps()),
        &clocks,
    )
    .expect("Failed to initialize serial");

    let (mut tx, _rx) = serial.split();

    // ── Основной цикл ───────────────────────────────────────────────────
    let mut cnt: i32 = 0;
    let mut delay = dp.TIM1.delay_ms(&clocks);

    // Выносим буфер из цикла для эффективности
    let mut buf = [0u8; ASCII_BUF_SIZE];

    loop {
        led.toggle();

        let len = int_to_ascii(cnt, &mut buf);

        for &byte in &buf[..len] {
            nb::block!(tx.write(byte)).expect("Failed to write byte");
        }
        nb::block!(tx.write(b'\r')).expect("Failed to write CR");
        nb::block!(tx.write(b'\n')).expect("Failed to write LF");

        cnt -= 1;

        delay.delay_ms(DELAY_MS);
    }
}
