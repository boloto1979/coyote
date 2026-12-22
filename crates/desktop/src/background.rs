use std::time::Duration;

use app_core::{CheckOutcome, Error, Schedule};
use chrono::Local;
use tauri::{AppHandle, Manager};

use crate::{AppReader, news, notification};

const TICK: Duration = Duration::from_secs(15);

pub fn start(app: AppHandle) {
    tauri::async_runtime::spawn(async move {
        let mut schedule = Schedule::default();
        loop {
            if let Err(error) = tick(&app, &mut schedule).await {
                eprintln!("background check failed: {error}");
                schedule.record(&Local::now(), CheckOutcome::Completed);
            }
            tokio::time::sleep(TICK).await;
        }
    });
}

async fn tick(app: &AppHandle, schedule: &mut Schedule) -> Result<(), Error> {
    let reader = app.state::<AppReader>();
    let now = Local::now();
    if !schedule.is_due(&now, reader.last_notified_day()?) {
        return Ok(());
    }

    let outcome = if schedule.only_notice_is_missing(&now) {
        CheckOutcome::Completed
    } else {
        news::refresh(app).await?.outcome
    };
    schedule.record(&now, outcome);

    let pending = reader.pending_notice(&now)?;
    if pending == 0 {
        return Ok(());
    }
    let settings = reader.settings()?;
    if settings.notification
        && let Err(error) = notification::send(app.clone(), pending, settings).await
    {
        eprintln!("notification failed: {error}");
        schedule.record(&now, CheckOutcome::NoticeFailed);
        return Ok(());
    }
    reader.confirm_notified(&now)
}
