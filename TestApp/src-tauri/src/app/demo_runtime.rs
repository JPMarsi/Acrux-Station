use super::{demo_flight as flight, state::AppState, ui_runtime::clear_snapshot};
use crate::modules::{fileHandler, serialController};
use std::{
    sync::Mutex,
    thread,
    time::{Duration, Instant},
};
use tauri::{AppHandle, Emitter, Manager};

// Serialize source changes with publication. A previous worker cannot leak
// packets into a new run even if STOP and START arrive in the same tick.
pub static SESSION: Mutex<Session> = Mutex::new(Session {
    generation: 0,
    tick: None,
});

pub struct Session {
    generation: u64,
    tick: Option<u32>,
}

impl Session {
    pub fn offset(&self) -> Option<u32> {
        self.tick.map(|_| flight::RELEASE / 4)
    }

    pub fn cancel(&mut self) {
        self.generation += 1;
        self.tick = None;
    }

    pub fn command(&mut self, app: &AppHandle, command: &str) -> Result<String, String> {
        match command {
            "DEMO START" => {
                if self.tick.is_some() {
                    return Err("Use DEMO STOP before starting another flight.".into());
                }
                if serialController::serial_is_open()
                    || super::serial_service::is_telemetry_active()
                    || fileHandler::file_csv_is_recording()
                {
                    return Err(
                        "Close serial and CSV recording with RESET before DEMO START.".into(),
                    );
                }
                self.cancel();
                self.tick = Some(0);
                clear_snapshot(&app.state::<AppState>(), app, self.offset())?;
                let generation = self.generation;
                let handle = app.clone();
                thread::spawn(move || run(handle, generation));
                Ok("DEMO started. Launch at 6 s, release at 27 s, touchdown at 160.5 s. DEMO STOP to exit.".into())
            }
            "DEMO STOP" if self.tick.is_some() => {
                self.cancel();
                clear_snapshot(&app.state::<AppState>(), app, None)?;
                Ok("DEMO stopped. Live commands available.".into())
            }
            "DEMO STOP" | "DEMO STATUS" if self.tick.is_none() => Ok("DEMO inactive.".into()),
            "DEMO STATUS" => {
                let tick = self.tick.unwrap();
                let phase = match tick {
                    flight::END => "landed, use DEMO STOP to exit",
                    t if t >= flight::RELEASE => "PocketQube descent",
                    _ => "Container only",
                };
                Ok(format!("DEMO {:.2} / 160.50 s - {phase}", tick as f32 / 4.))
            }
            _ => Err("Use DEMO START, DEMO STATUS or DEMO STOP.".into()),
        }
    }
}

fn run(app: AppHandle, generation: u64) {
    let start = Instant::now();
    let state = app.state::<AppState>();
    for tick in 0..=flight::END {
        thread::sleep(Duration::from_millis(250 * tick as u64).saturating_sub(start.elapsed()));
        let mut session = SESSION.lock().unwrap();
        if generation != session.generation {
            return;
        }
        session.tick = Some(tick);
        if let Some(c) = flight::container(tick) {
            *state.container_telemetry.lock().unwrap() = c.clone();
            let _ = app.emit("container-telemetry-update", c);
        }
        if let Some(p) = flight::pocket(tick) {
            *state.pocketqube_telemetry.lock().unwrap() = p.clone();
            let _ = app.emit("pocketqube-telemetry-update", p);
        }
    }
}
