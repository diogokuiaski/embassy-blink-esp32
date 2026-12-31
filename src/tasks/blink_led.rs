use embassy_time::Timer;
use esp_hal::gpio::Output;

#[embassy_executor::task]
pub async fn run(mut led: Output<'static>) -> ! {
    loop {
        led.toggle();
        Timer::after_millis(500).await;
    }
}
