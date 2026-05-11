#![no_std]
#![no_main]

use embassy_executor::Spawner;
use embassy_futures::join::join;
use embassy_time::Timer;

use defmt_rtt as _;
use panic_probe as _;

// Some early attempts at repros suggested that using timestamp in log was a contributing factor,
// but this repro works with or without defmt::timestamp!().
defmt::timestamp!("{=u64:us}", embassy_time::Instant::now().as_micros());

async fn joined_fn() {
    defmt::info!("joined_fn start");
    loop {
        Timer::after_millis(1000).await;
        defmt::info!("joined_fn loop");
    }
}
/*
#[embassy_executor::task]
async fn task() {
    defmt::info!("task start");
    loop {
        Timer::after_millis(1000).await;
        defmt::info!("task loop");
    }
}
*/
#[embassy_executor::main]
async fn main(_spawner: Spawner) {
    cortex_m::asm::delay(320_000); // ~50ms, avoids hard fault if debugger attached early

    embassy_nrf::init(Default::default());

    defmt::info!("Starting...");
    join(joined_fn(), async {
    loop {
        Timer::after_millis(1000).await;
        defmt::info!("main loop");
    }
    }).await;
    /* Using the below does not seem to trigger the bug 
    _spawner.spawn(task().unwrap());
    loop {
        Timer::after_millis(1000).await;
        defmt::info!("main loop");
    }
    */
}
