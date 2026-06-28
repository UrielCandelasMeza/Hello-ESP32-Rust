#![no_std]
#![no_main]

use esp_hal::{
    delay::Delay,
    gpio::{Level, Output, OutputConfig},
    i2c::master::{Config as i2c_config, I2c},
    main,
};

use embedded_hal::delay::DelayNs;

use core::fmt::Write;

// La librería compatible con embedded-hal 1.0
use i2c_character_display::{CharacterDisplayPCF8574T, LcdDisplayType};

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    esp_hal::system::software_reset()
}

esp_bootloader_esp_idf::esp_app_desc!();

#[main]
fn main() -> ! {
    let peripherals = esp_hal::init(esp_hal::Config::default());
    let mut delay = Delay::new();

    let i2c = I2c::new(peripherals.I2C0, i2c_config::default())
        .unwrap()
        .with_sda(peripherals.GPIO21)
        .with_scl(peripherals.GPIO22);

    let mut lcd = CharacterDisplayPCF8574T::new(i2c, LcdDisplayType::Lcd16x2, delay);

    if let Err(e) = lcd.init() {
        panic!("Error initializing LCD: {}", e);
    }

    let text: &str = "Hola ESP32!!! \n desde Rust";

    write!(lcd, "{}", text).unwrap();

    let mut led = Output::new(peripherals.GPIO33, Level::Low, OutputConfig::default());

    let mut last_state = true;

    loop {
        if !last_state {
            led.set_high();
            write!(lcd, "{}", text).unwrap();
        } else {
            led.set_low();
            if let Err(e) = lcd.backlight(true).unwrap().clear().unwrap().home() {
                panic!("Error cleaning LCD: {}", e);
            }
        }

        last_state = !last_state;

        delay.delay_ms(1000);
    }
}
