use std::error::Error;
use std::io::Cursor;

use app_core::settings::MAX_VOLUME;
use rodio::{DeviceSinkBuilder, play};

const NEWS: &[u8] = include_bytes!("../../../assets/sounds/coyote-amanhecer.wav");
const DO_NOT_DISTURB: &str = "cosmic/com.system76.CosmicNotifications/v1/do_not_disturb";

pub fn announce_news(volume: u8) {
    if !do_not_disturb() {
        preview_news(volume);
    }
}

pub fn preview_news(volume: u8) {
    std::thread::spawn(move || {
        if let Err(error) = play_to_end(NEWS, volume) {
            eprintln!("sound failed: {error}");
        }
    });
}

fn play_to_end(sound: &'static [u8], volume: u8) -> Result<(), Box<dyn Error>> {
    let mut device = DeviceSinkBuilder::open_default_sink()?;
    device.log_on_drop(false);
    let player = play(device.mixer(), Cursor::new(sound))?;
    player.set_volume(f32::from(volume) / f32::from(MAX_VOLUME));
    player.sleep_until_end();
    Ok(())
}

fn do_not_disturb() -> bool {
    dirs::config_dir()
        .and_then(|path| std::fs::read_to_string(path.join(DO_NOT_DISTURB)).ok())
        .is_some_and(|value| value.trim() == "true")
}
