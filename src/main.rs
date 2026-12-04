#![no_std]
#![no_main]

extern crate alloc;

use adafruit_7segment::{AsciiChar, Index, SevenSegment};
use embassy_executor::Spawner;
use embassy_time::{Duration, with_timeout};
use embedded_hal_compat::ReverseCompat;
use esp_backtrace as _;
use esp_hal::{
    clock::CpuClock, i2c::master::I2c, interrupt::software::SoftwareInterruptControl, ram,
    timer::timg::TimerGroup,
};
use ht16k33::{Dimming, Display, HT16K33};

mod geolocation;
mod network;
mod ntp;
mod sun;

esp_bootloader_esp_idf::esp_app_desc!();

// Default I²C address for the HT16K33 backpack. Address jumpers can change it.
const DISPLAY_ADDRESS: u8 = 0x70;
const DIGIT_POSITIONS: [Index; 4] = [Index::One, Index::Two, Index::Three, Index::Four];
const MILLIS_PER_MINUTE: u64 = 60_000;
const MINUTES_PER_DAY: u64 = 24 * 60;
const MILLIS_PER_DAY: u64 = MILLIS_PER_MINUTE * MINUTES_PER_DAY;

#[esp_rtos::main]
async fn main(spawner: Spawner) -> ! {
    let peripherals = esp_hal::init(esp_hal::Config::default().with_cpu_clock(CpuClock::max()));
    // Wi-Fi needs heap memory and a running scheduler before it starts.
    esp_alloc::heap_allocator!(#[ram(reclaimed)] size: 64 * 1024);
    esp_alloc::heap_allocator!(size: 36 * 1024);
    let timer = TimerGroup::new(peripherals.TIMG0);
    let interrupts = SoftwareInterruptControl::new(peripherals.SW_INTERRUPT);
    esp_rtos::start(timer.timer0, interrupts.software_interrupt0);
    let i2c = I2c::new(peripherals.I2C0, esp_hal::i2c::master::Config::default())
        .unwrap()
        .with_sda(peripherals.GPIO21)
        .with_scl(peripherals.GPIO22);

    // The display driver expects embedded-hal 0.2. Adapt the ESP32 I²C bus from 1.0.
    let mut display = HT16K33::new(i2c.reverse(), DISPLAY_ADDRESS);
    display.initialize().expect("HT16K33 initialization failed");
    display.set_dimming(Dimming::BRIGHTNESS_5_16).unwrap();

    // Show --:-- until both geolocation and NTP succeed.
    for position in DIGIT_POSITIONS {
        display
            .update_buffer_with_char(position, AsciiChar::new('-'))
            .unwrap();
    }
    display.update_buffer_with_colon(true);
    display.write_display_buffer().unwrap();
    display.set_display(Display::ON).unwrap();
    if let Some(http) = network::start(spawner, peripherals.WIFI) {
        esp_println::println!("Waiting for geolocation and NTP before displaying local time.");
        spawner.spawn(geolocation::locate(http).unwrap());
    }

    let mut location = geolocation::LOCATION.wait().await;
    let mut sample = ntp::SYNCED_TIME.wait().await;
    let mut displayed_minute = None;
    let mut solar_events = None;
    let mut solar_day = None;
    let mut brightness = 5;

    loop {
        // Clear old segments so a skipped leading zero leaves that digit blank.
        // The clear also removes the colon, so add it back before drawing.
        display.clear_display_buffer();
        display.update_buffer_with_colon(true);

        // Advance the last NTP sample with the ESP32's monotonic clock.
        // This keeps the display ticking while Wi-Fi is down.
        let (utc_millis, received_at) = sample;
        let now = utc_millis + received_at.elapsed().as_millis();
        if let Some(updated) = geolocation::LOCATION.try_take() {
            location = updated;
            solar_day = None;
        }
        let day = now / MILLIS_PER_DAY;
        if solar_day != Some(day) {
            solar_events = sun::get_solar_events(location.latitude, location.longitude, now);
            // Retry a failed calculation on the next wake instead of caching failure.
            solar_day = solar_events.as_ref().map(|_| day);
        }
        if let Some(events) = &solar_events {
            let updated = events.brightness_at(now);
            if brightness != updated {
                display
                    .set_dimming(Dimming::from_bits_truncate(updated - 1))
                    .unwrap();
                brightness = updated;
            }
        }
        let local_millis = i64::try_from(now).expect("UTC timestamp out of range")
            + i64::from(location.timezone_offset) * 1000;
        let minute = local_millis.rem_euclid(MILLIS_PER_DAY as i64) as u64 / MILLIS_PER_MINUTE;
        if displayed_minute != Some(minute) {
            let (hours, minutes) = ((minute / 60) as u8, (minute % 60) as u8);
            // Convert to 12-hour time, mapping midnight and noon to 12.
            let hour_12 = (hours + 11) % 12 + 1;
            let digits = [hour_12 / 10, hour_12 % 10, minutes / 10, minutes % 10];
            for (position, digit) in DIGIT_POSITIONS.into_iter().zip(digits) {
                // Skip leading zero for the hour in 12-hour format.
                if position == Index::One && digit == 0 {
                    continue;
                }
                display.update_buffer_with_digit(position, digit);
            }
            // A digit write clears its decimal point. Set the PM dot after drawing the digits.
            display.update_buffer_with_dot(Index::Four, hours >= 12);

            display.write_display_buffer().unwrap();
            displayed_minute = Some(minute);
        }

        // Wake for the next minute boundary or apply a fresh NTP sample immediately.
        let until_next_minute = Duration::from_millis(
            MILLIS_PER_MINUTE - local_millis.rem_euclid(MILLIS_PER_MINUTE as i64) as u64,
        );
        if let Ok(updated) = with_timeout(until_next_minute, ntp::SYNCED_TIME.wait()).await {
            sample = updated;
        }
    }
}
