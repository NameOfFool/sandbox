#![deny(unsafe_code)]
#![no_main]
#![no_std]

// Halt on panic
use cortex_m_rt::entry;
use panic_halt as _;

#[rtic::app(device = stm32f4xx_hal::pac, peripherals = true)]
mod app {
    use embedded_graphics::{
        mono_font::{iso_8859_5::*, MonoTextStyleBuilder},
        pixelcolor::BinaryColor,
        prelude::*,
        text::{Baseline, Text},
    };
    use rtic_monotonics::{stm32::prelude::*};
    use ssd1306::{prelude::*, I2CDisplayInterface, Ssd1306};
    use stm32f4xx_hal::i2c::I2c;
    use stm32f4xx_hal::{
        prelude::*,
        rcc::Config,
    };

    stm32_tim3_monotonic!(Mono, 1_000_000);

    #[shared]
    struct Shared {}

    // Local resources go here
    #[local]
    struct Local {}

    #[init]
    fn init(ctx: init::Context) -> (Shared, Local) {
        // Установка частоты системных часов (максимум 84 для STM32F401)
        let mut rcc = ctx.device.RCC.freeze(Config::DEFAULT.sysclk(48.MHz()));

        // Инициализация таймера
        ctx.device.TIM3.monotonic64_us(&mut rcc);

        // Получение периферии
        let gpiob = ctx.device.GPIOB.split(&mut rcc);

        let scl = gpiob.pb6;
        let sda = gpiob.pb7;

        let i2c = I2c::new(
            ctx.device.I2C1,
            (scl, sda),
            stm32f4xx_hal::i2c::Mode::standard(100.kHz()),
            &mut rcc,
        );

        // Запуск таймера с частотой 48
        Mono::start(48_000_000);

        // OLED SSD1306
        let interface = I2CDisplayInterface::new(i2c);

        let mut display = Ssd1306::new(interface, DisplaySize128x64, DisplayRotation::Rotate0)
            .into_buffered_graphics_mode();
        display.init().unwrap();

        let text_style = MonoTextStyleBuilder::new()
            .font(&FONT_8X13)
            .text_color(BinaryColor::On)
            .build();

        Text::with_baseline("Ты пидор", Point::new(0, 26), text_style, Baseline::Top)
            .draw(&mut display)
            .unwrap();

        display.flush().unwrap();

        // Передача через ресурсы пина индикатора для переключения через tick
        (Shared {}, Local {})
    }
}
