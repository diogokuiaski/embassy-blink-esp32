use embassy_time::Timer;

#[embassy_executor::task]
pub async fn run() -> ! {
    loop {
        log::info!("Monitor task is running");
        Timer::after_millis(1000).await;
    }
}
