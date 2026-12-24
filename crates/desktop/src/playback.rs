use std::error::Error;
use std::io::Cursor;
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::time::Duration;

use rodio::{Decoder, DeviceSinkBuilder, Player, Source};

const PROGRESS_INTERVAL: Duration = Duration::from_millis(250);

pub enum Control {
    TogglePause,
    Pause,
    Resume,
    Stop,
}

#[derive(Debug, Clone, Copy)]
pub struct Progress {
    pub paused: bool,
    pub position: Duration,
    pub duration: Duration,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Ending {
    Finished,
    Stopped,
}

pub fn play(
    audio: Vec<u8>,
    start: f64,
    controls: &Receiver<Control>,
    mut report: impl FnMut(Progress),
) -> Result<Ending, Box<dyn Error>> {
    let source = Decoder::try_from(Cursor::new(audio))?;
    let duration = source.total_duration().unwrap_or_default();
    let mut device = DeviceSinkBuilder::open_default_sink()?;
    device.log_on_drop(false);
    let player = Player::connect_new(device.mixer());
    if start > 0.0 {
        player.pause();
        player.append(source);
        if let Err(error) = player.try_seek(duration.mul_f64(start)) {
            eprintln!("audio started from the beginning: {error}");
        }
        player.play();
    } else {
        player.append(source);
    }

    while !player.empty() {
        report(Progress {
            paused: player.is_paused(),
            position: player.get_pos().min(duration),
            duration,
        });
        match controls.recv_timeout(PROGRESS_INTERVAL) {
            Ok(Control::Resume) => player.play(),
            Ok(Control::TogglePause) if player.is_paused() => player.play(),
            Ok(Control::Pause | Control::TogglePause) => player.pause(),
            Ok(Control::Stop) | Err(RecvTimeoutError::Disconnected) => return Ok(Ending::Stopped),
            Err(RecvTimeoutError::Timeout) => {}
        }
    }
    Ok(Ending::Finished)
}
