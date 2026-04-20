# STM32 Blink Rust Project

Проект на языке Rust для микроконтроллера **STM32F446**, демонстрирующий базовую работу с периферией: мигание светодиодом и вывод данных через UART.

## Описание функциональности

Проект выполняет следующие задачи:
- Мигание встроенным светодиодом на пине **PA5**
- Вывод счётчика (убывающие значения `i32`) через **USART2** (TX: PA2, RX: PA3) со скоростью 115200 бод
- Преобразование целых чисел в ASCII-строку без использования стандартной библиотеки
- Корректная обработка граничного значения `i32::MIN` (-2147483648) без переполнения

## Требования к тулчейну

Для сборки и прошивки проекта необходимо установить следующие компоненты:

### 1. Rust Toolchain

Установите стабильную версию Rust через [rustup](https://rustup.rs/):

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

После установки добавьте целевую платформу ARM Cortex-M4:

```bash
rustup target add thumbv7em-none-eabihf
```

Проверка установки:

```bash
rustc --version
cargo --version
rustup target list --installed
```

### 2. LLVM и Clang

Необходимы для линковки и работы с embedded-проектами:

**Ubuntu/Debian:**
```bash
sudo apt update
sudo apt install llvm clang lld
```

**macOS (через Homebrew):**
```bash
brew install llvm clang lld
```

**Windows:**
Скачайте установщик с [официального сайта LLVM](https://llvm.org/) или используйте Chocolatey:
```powershell
choco install llvm
```

### 3. Cargo Binutils

Утилиты для работы с бинарными файлами микроконтроллеров:

```bash
cargo install cargo-binutils
rustup component add llvm-tools-preview
```

Проверка:
```bash
cargo size --version
cargo objdump --version
```

### 4. OpenOCD (опционально, для отладки)

Инструмент для прошивки и отладки через JTAG/SWD:

**Ubuntu/Debian:**
```bash
sudo apt install openocd
```

**macOS:**
```bash
brew install openocd
```

**Windows:**
Скачайте с [официального сайта OpenOCD](http://openocd.org/pages/getting-openocd.html)

### 5. Probe-rs (альтернатива OpenOCD, рекомендуется)

Современный инструмент для прошивки и отладки:

```bash
cargo install probe-rs-tools
```

Проверка:
```bash
probe-rs --version
probe-rs chip-info
```

## Сборка проекта

### Отладочная сборка

```bash
cargo build
```

### Релизная сборка (с оптимизацией по размеру)

```bash
cargo build --release
```

### Проверка размера бинарного файла

```bash
cargo size --release
```

## Прошивка устройства

### С помощью probe-rs (рекомендуется)

```bash
probe-rs run --release
```

Или для прошивки без запуска отладки:

```bash
probe-rs download --release
```

### С помощью cargo-embed

Проект включает конфигурацию `Embed.toml` для `cargo-embed`:

```bash
cargo install cargo-embed
cargo embed --release
```

### С помощью OpenOCD и GDB

1. Запустите OpenOCD:
```bash
openocd -f openocd.cfg
```

2. В другом терминале подключите GDB:
```bash
arm-none-eabi-gdb target/thumbv7em-none-eabihf/release/stm32-blink-rust
```

Внутри GDB:
```gdb
target remote :3333
load
monitor reset halt
continue
```

## Конфигурация

### Память (memory.x)

Файл `memory.x` определяет карту памяти для STM32F446:
- FLASH: 512 KB, начало по адресу 0x08000000
- RAM: 128 KB, начало по адресу 0x20000000

При использовании другой модели STM32 отредактируйте этот файл соответственно.

### Embed.toml

Конфигурация для `cargo-embed`:
- Протокол отладки: SWD
- Частота: 2 MHz
- Целевой чип: STM32F446RETx

## Структура проекта

```
.
├── Cargo.toml          # Зависимости и настройки компиляции
├── Cargo.lock          # Зафиксированные версии зависимостей
├── Embed.toml          # Конфигурация cargo-embed
├── memory.x            # Карта памяти
├── linker.x            # Скрипт линковщика (пустой, используется из cortex-m-rt)
├── openocd.cfg         # Конфигурация OpenOCD
└── src/
    └── main.rs         # Основной код приложения
```

## Особенности реализации

### no_std окружение

Проект использует атрибуты `#![no_std]` и `#![no_main]`, что означает:
- Отсутствие стандартной библиотеки Rust
- Собственная точка входа через `cortex_m_rt::entry`
- Обработчик паники через `panic_halt` (зацикливание при панике)

### Оптимизации

В `Cargo.toml` настроены профили для минимизации размера кода:
- `opt-level = "s"` — оптимизация по размеру
- `lto = true` — межмодульная оптимизация
- `panic = "abort"` — отсутствие таблиц unwinding

### Безопасная работа с периферией

Использование HAL (`stm32f4xx-hal`) обеспечивает:
- Типобезопасную настройку пинов
- Проверку тактирования
- Абстракцию над регистрами

## Устранение неполадок

### Ошибка: "No such file or directory" при сборке

Убедитесь, что установлен таргет:
```bash
rustup target add thumbv7em-none-eabihf
```

### Ошибка линковки

Проверьте установку `lld` или `arm-none-eabi-ld`:
```bash
lld --version
# или
arm-none-eabi-ld --version
```

### Устройство не определяется

- Проверьте подключение ST-Link/V2 или другого программатора
- Убедитесь, что драйверы установлены
- Попробуйте другую частоту SWD в `Embed.toml`

### Паника при выполнении

Программа зациклится (благодаря `panic_halt`). Для отладки:
- Используйте `probe-rs gdb`
- Проверьте точки останова в коде
- Добавьте логирование через UART

## Лицензия

Этот проект распространяется под лицензией MIT.

## Дополнительные ресурсы

- [The Embedded Rust Book](https://docs.rust-embedded.org/book/)
- [Discovery — обучение embedded Rust](https://docs.rust-embedded.org/discovery/)
- [STM32F446 Reference Manual](https://www.st.com/resource/en/reference_manual/rm0390-stm32f446xx-advanced-armbased-32bit-mcus-stmicroelectronics.pdf)
- [cortex-m-rt документация](https://docs.rs/cortex-m-rt/)
- [stm32f4xx-hal документация](https://docs.rs/stm32f4xx-hal/)
