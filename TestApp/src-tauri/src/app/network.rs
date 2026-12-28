use super::{demo_flight, lan::Endpoint};
use serde_json::{json, Value};
use std::{
    collections::HashMap,
    net::{SocketAddr, TcpStream},
    sync::{
        atomic::{AtomicBool, AtomicU64, Ordering},
        LazyLock, Mutex,
    },
    thread,
    time::{Duration, Instant},
};
use tauri::{AppHandle, Emitter, Manager};
use tungstenite::Message;

pub static BENCHMARK: AtomicBool = AtomicBool::new(false);
static RUNNING: AtomicBool = AtomicBool::new(false);
static RTT: AtomicU64 = AtomicU64::new(u64::MAX);
static BUFFER: AtomicU64 = AtomicU64::new(0);
static RESET: AtomicU64 = AtomicU64::new(0);
static RENDER: Mutex<Value> = Mutex::new(Value::Null);
static REPORTS: LazyLock<Mutex<HashMap<SocketAddr, (Instant, Value)>>> =
    LazyLock::new(Default::default);

pub fn settings() -> (u64, u64) {
    (
        BUFFER.load(Ordering::Relaxed),
        RESET.load(Ordering::Relaxed),
    )
}

// A remote peer can only submit a small diagnostic record. Never dispatch its text as a command.
pub fn report(peer: SocketAddr, data: &str) {
    if data.len() > 1024 {
        return;
    }
    let Ok(v) = serde_json::from_str::<Value>(data) else {
        return;
    };
    if !matches!(v["view"].as_str(), Some("pocketqube" | "flight")) || v["reset"] != settings().1 {
        return;
    }
    let mut reports = REPORTS.lock().unwrap();
    reports.retain(|_, (at, _)| at.elapsed() < Duration::from_secs(5));
    reports.insert(peer, (Instant::now(), v));
}
pub fn command(cmd: &str) -> Result<String, String> {
    if let Some(arg) = cmd.strip_prefix("NET BUFFER ") {
        let ms = arg
            .parse::<u64>()
            .ok()
            .filter(|n| *n <= 1000)
            .ok_or("Use NET BUFFER 0..1000")?;
        BUFFER.store(ms, Ordering::Relaxed);
        return Ok(format!(
            "LAN display buffer: {ms} ms. Local views unchanged."
        ));
    }
    if cmd == "NET RESET" {
        RESET.fetch_add(1, Ordering::Relaxed);
        REPORTS.lock().unwrap().clear();
        return Ok("Network statistics reset.".into());
    }
    if !matches!(cmd, "NET STATUS" | "NET STATS") {
        return Err("Use HELP NET".into());
    }
    let mut out = format!("LAN buffer: {} ms", settings().0);
    let reports = REPORTS.lock().unwrap();
    let mut count = 0;
    for (addr, (at, v)) in reports
        .iter()
        .filter(|(_, (at, _))| at.elapsed() < Duration::from_secs(5))
    {
        count += 1;
        out += &format!(
            "\n{} · {} · report {} ms ago",
            addr.ip(),
            v["view"].as_str().unwrap_or("?"),
            at.elapsed().as_millis()
        );
        if cmd == "NET STATS" {
            let n = |k: &str| v[k].as_u64().unwrap_or(0);
            let ui = |k: &str| v["ui"][k].as_u64().unwrap_or(0);
            let rtt = v["rtt"]
                .as_u64()
                .filter(|n| *n < 10000)
                .map(|n| format!("{n} ms"))
                .unwrap_or_else(|| "N/A".into());
            out += &format!("\nUDP RTT {rtt} · UI {} fps", ui("fps"));
            out+=&format!("\nRX {} samples · reconnects {}\nMax interval: host {} ms / RX {} ms\nMean jitter {} ms · max {} ms\nChart batch max {} ms · UI gap max {} ms\nPending {} · late {}",
                n("rx"),n("reconnects"),n("host"),n("gap"),n("jitter"),n("peak"),ui("chart"),ui("gap"),ui("pending"),ui("late"));
        }
    }
    if count == 0 {
        out += "\nNo recent client reports.";
    }
    Ok(out)
}

#[tauri::command]
pub fn render_stats(stats: Value) {
    *RENDER.lock().unwrap() = stats;
}

#[derive(Default)]
struct Timing {
    previous: Option<(u64, u64)>,
    rx: u64,
    host: u64,
    gap: u64,
    sum: u64,
    peak: u64,
    intervals: u64,
}
impl Timing {
    fn sample(&mut self, sent: u64, received: u64) {
        self.rx += 1;
        if let Some((s, r)) = self.previous {
            let source = sent.saturating_sub(s);
            let arrival = received.saturating_sub(r);
            let jitter = source.abs_diff(arrival);
            self.host = self.host.max(source);
            self.gap = self.gap.max(arrival);
            self.sum += jitter;
            self.peak = self.peak.max(jitter);
            self.intervals += 1;
        }
        self.previous = Some((sent, received));
    }
}

// Probe the lobby independently so an unanswered ping cannot delay telemetry.
fn measure_rtt(addr: SocketAddr) -> Option<()> {
    if !addr.is_ipv4() {
        return None;
    }
    loop {
        let socket = std::net::UdpSocket::bind("0.0.0.0:0").ok()?;
        socket.connect((addr.ip(), super::lobby::PORT)).ok()?;
        socket
            .set_read_timeout(Some(Duration::from_millis(800)))
            .ok()?;
        let start = Instant::now();
        let mut data = [0u8; 32];
        let valid = socket.send(b"ACRUX-RTT").is_ok()
            && socket.recv(&mut data).ok() == Some(9)
            && &data[..9] == b"ACRUX-RTT";
        RTT.store(
            if valid {
                start.elapsed().as_millis() as u64
            } else {
                u64::MAX
            },
            Ordering::Relaxed,
        );
        thread::sleep(Duration::from_secs(2));
    }
}

pub(super) fn receive(
    addr: SocketAddr,
    view: &str,
    reconnects: u64,
    mut publish: impl FnMut(Value) -> bool,
) -> Option<()> {
    let stream = TcpStream::connect_timeout(&addr, Duration::from_secs(3)).ok()?;
    stream.set_nodelay(true).ok()?;
    stream.set_read_timeout(Some(Duration::from_secs(4))).ok()?;
    stream
        .set_write_timeout(Some(Duration::from_secs(2)))
        .ok()?;
    let (mut ws, _) = tungstenite::client(format!("ws://{addr}"), stream).ok()?;
    let start = Instant::now();
    let mut last = None::<Instant>;
    let mut epoch = None;
    let mut stats = Timing::default();
    loop {
        let msg = ws.read().ok()?;
        if msg.is_close() {
            return None;
        }
        if !msg.is_text() {
            continue;
        }
        let now = start.elapsed().as_millis() as u64;
        let mut frame: Value = serde_json::from_str(msg.to_text().ok()?).ok()?;
        let reset = frame["reset"].as_u64().unwrap_or(0);
        if epoch != Some(reset) {
            epoch = Some(reset);
            stats = Timing::default();
            last = None;
        }
        for event in frame["events"].as_array()? {
            if event[0] == "telemetry-session-reset" {
                stats = Timing::default();
            }
            if event[0] == "pocketqube-telemetry-update"
                && event[2]
                    .as_u64()
                    .is_some_and(|ts| frame["sent"].as_u64().unwrap_or(0).saturating_sub(ts) < 1500)
            {
                stats.sample(event[2].as_u64()?, now);
            }
        }
        if last.is_none_or(|t| t.elapsed() >= Duration::from_millis(900)) {
            let ui = RENDER.lock().ok()?.clone();
            let report = json!({"rtt":RTT.load(Ordering::Relaxed),"view":view,"rx":stats.rx,"host":stats.host,"gap":stats.gap,"jitter":stats.sum/stats.intervals.max(1),"peak":stats.peak,"reconnects":reconnects,"reset":reset,"ui":ui});
            ws.send(Message::text(report.to_string())).ok()?;
            last = Some(Instant::now());
        }
        if !publish(frame) {
            return Some(());
        }
    }
}

#[tauri::command]
pub fn start_receiver(app: AppHandle, window: tauri::WebviewWindow) -> Result<(), String> {
    let addr = *app.state::<Endpoint>().0.lock().unwrap();
    let view = window.label().to_string();
    if RUNNING.swap(true, Ordering::SeqCst) {
        return Ok(());
    }
    if let Some(addr) = addr {
        thread::spawn(move || measure_rtt(addr));
        thread::spawn(move || {
            for attempt in 0.. {
                let _ = receive(addr, &view, attempt, |frame| {
                    app.emit("lan-frame", frame).is_ok()
                });
                let _ = app.emit("lan-disconnected", ());
                thread::sleep(Duration::from_millis(1200));
            }
        });
    } else if BENCHMARK.load(Ordering::SeqCst) && view == "pocketqube" {
        thread::spawn(move || {
            let start = Instant::now();
            for tick in demo_flight::RELEASE..=demo_flight::END {
                let due = Duration::from_millis((tick - demo_flight::RELEASE) as u64 * 250);
                thread::sleep(due.saturating_sub(start.elapsed()));
                let _ = app.emit(
                    "pocketqube-telemetry-update",
                    demo_flight::pocket(tick).unwrap(),
                );
            }
        });
    } else {
        RUNNING.store(false, Ordering::SeqCst);
        return Err("No remote source".into());
    }
    Ok(())
}
