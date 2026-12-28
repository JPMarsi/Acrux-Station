use serde_json::{json, Value};
use std::{
    collections::VecDeque,
    net::{SocketAddr, TcpListener, TcpStream},
    sync::{Arc, Condvar, LazyLock, Mutex},
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
use tauri::{Listener, Manager};
use tungstenite::Message;

const EVENTS: [&str; 6] = [
    "container-telemetry-update",
    "pocketqube-telemetry-update",
    "telemetry-session-reset",
    "zero-attitude",
    "link-status-update",
    "csv-recording-update",
];

pub enum Station {
    Setup,
    Local,
    Host(SocketAddr),
    Client(String, SocketAddr),
}

impl Station {
    pub fn parse(args: &[String]) -> Result<Self, String> {
        let usage = "Use --host IP:PORT or --client pocketqube|flight IP:PORT";
        match args {
            [] => Ok(Self::Setup),
            [flag] if flag == "--local" => Ok(Self::Local),
            [flag, addr] if flag == "--host" => Ok(Self::Host(addr.parse().map_err(|_| usage)?)),
            [flag, view, addr]
                if flag == "--client" && matches!(view.as_str(), "pocketqube" | "flight") =>
            {
                Ok(Self::Client(view.clone(), addr.parse().map_err(|_| usage)?))
            }
            _ => Err(usage.into()),
        }
    }
}

#[derive(Default)]
pub struct Endpoint(pub Mutex<Option<SocketAddr>>);

#[tauri::command]
pub fn telemetry_endpoint(endpoint: tauri::State<Endpoint>) -> Option<String> {
    if super::network::BENCHMARK.load(std::sync::atomic::Ordering::SeqCst) {
        return Some("benchmark".into());
    }
    endpoint
        .0
        .lock()
        .unwrap()
        .map(|addr| format!("ws://{addr}"))
}

pub fn start_server(app: &tauri::AppHandle, listener: TcpListener) {
    let log = Arc::new(Feed::default());
    for name in EVENTS {
        let history = log.clone();
        app.listen(name, move |event| {
            if let Ok(payload) = serde_json::from_str(event.payload()) {
                history.publish(name, payload);
            }
        });
    }
    thread::spawn(move || serve(listener, log));
}

pub fn open_views(app: &tauri::AppHandle, views: &[&str]) -> tauri::Result<()> {
    for config in &app.config().app.windows {
        if views.contains(&config.label.as_str()) && app.get_webview_window(&config.label).is_none()
        {
            tauri::WebviewWindowBuilder::from_config(app, config)?.build()?;
        }
    }
    Ok(())
}

pub fn setup(app: &tauri::App) -> tauri::Result<()> {
    let handle = app.handle();
    match app.state::<Station>().inner() {
        Station::Setup => open_views(handle, &["setup"]),
        Station::Local => {
            super::setup(handle);
            open_views(handle, &["container", "pocketqube", "flight"])
        }
        Station::Host(addr) => {
            super::setup(handle);
            start_server(handle, TcpListener::bind(addr)?);
            open_views(handle, &["container"])
        }
        Station::Client(view, addr) => {
            *app.state::<Endpoint>().0.lock().unwrap() = Some(*addr);
            open_views(handle, &[view])
        }
    }
}

static CLOCK: LazyLock<Instant> = LazyLock::new(Instant::now);
fn millis() -> u64 {
    CLOCK.elapsed().as_millis() as u64
}

#[derive(Default)]
struct Feed {
    history: Mutex<History>,
    changed: Condvar,
}
impl Feed {
    fn publish(&self, name: &str, payload: Value) {
        self.history.lock().unwrap().record(name, payload);
        self.changed.notify_all();
    }
}

// Only the event log is shared. Socket writes never run on the serial thread.
#[derive(Default)]
struct History {
    events: VecDeque<Arc<Value>>,
    next: u64,
    link: Value,
    csv: Value,
}

impl History {
    fn record(&mut self, name: &str, payload: Value) {
        match name {
            "link-status-update" => {
                self.link = payload;
                return;
            }
            "csv-recording-update" => {
                self.csv = payload;
                return;
            }
            "telemetry-session-reset" => self.events.clear(),
            _ => {}
        }
        if self.events.len() >= 32768 {
            self.events.pop_front();
        }
        self.events
            .push_back(Arc::new(json!([name, payload, millis()])));
        self.next += 1;
    }

    fn batch(&self, cursor: u64) -> (u64, Vec<Arc<Value>>, Value, Value) {
        let start = self.next - self.events.len() as u64;
        let first = cursor.max(start);
        let events: Vec<_> = self
            .events
            .iter()
            .skip((first - start) as usize)
            .take(128)
            .cloned()
            .collect();
        (first, events, self.link.clone(), self.csv.clone())
    }
}

fn serve(listener: TcpListener, history: Arc<Feed>) {
    let session = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos()
        .to_string();
    let clients = Arc::new(());
    for stream in listener.incoming().flatten() {
        if Arc::strong_count(&clients) > 8 {
            continue;
        }
        let slot = clients.clone();
        let log = history.clone();
        let id = session.clone();
        thread::spawn(move || {
            let _ = stream_events(stream, log, &id);
            drop(slot);
        });
    }
}

fn stream_events(stream: TcpStream, log: Arc<Feed>, session: &str) -> Option<()> {
    stream
        .set_write_timeout(Some(Duration::from_secs(3)))
        .ok()?;
    stream.set_read_timeout(Some(Duration::from_secs(3))).ok()?;
    stream.set_nodelay(true).ok()?;
    let peer = stream.peer_addr().ok()?;
    let config = tungstenite::protocol::WebSocketConfig::default()
        .max_message_size(Some(2048))
        .max_frame_size(Some(2048));
    let mut socket = tungstenite::accept_with_config(stream, Some(config)).ok()?;
    let mut cursor = 0;
    let mut previous = None;
    loop {
        let (first, events, link, csv) = {
            let history = log.history.lock().ok()?;
            let (history, _) = log
                .changed
                .wait_timeout_while(history, Duration::from_secs(1), |h| {
                    h.next == cursor
                        && previous
                            .as_ref()
                            .is_some_and(|(l, c)| *l == h.link && *c == h.csv)
                })
                .ok()?;
            history.batch(cursor)
        };
        let (buffer, reset) = super::network::settings();
        let values: Vec<_> = events.iter().map(Arc::as_ref).collect();
        let frame = json!({"session":session,"first":first,"events":values,"link":link,"csv":csv,"sent":millis(),"buffer":buffer,"reset":reset});
        socket.send(Message::text(frame.to_string())).ok()?;
        cursor = first + events.len() as u64;
        previous = Some((link, csv));

        // Consume diagnostic reports without waiting for any client response.
        socket.get_ref().set_nonblocking(true).ok()?;
        for _ in 0..4 {
            match socket.read() {
                Ok(Message::Text(text)) => super::network::report(peer, &text),
                Ok(Message::Close(_)) => return None,
                Ok(_) => {}
                Err(tungstenite::Error::Io(e)) if e.kind() == std::io::ErrorKind::WouldBlock => {
                    break
                }
                Err(_) => return None,
            }
        }
        socket.get_ref().set_nonblocking(false).ok()?;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn two_readers_reconnect_and_reset() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let endpoint = format!("ws://{}", listener.local_addr().unwrap());
        let log = Arc::new(Feed::default());
        let server = log.clone();
        thread::spawn(move || serve(listener, server));
        let read = || {
            let (mut socket, _) = tungstenite::connect(endpoint.as_str()).unwrap();
            let frame: Value =
                serde_json::from_str(socket.read().unwrap().to_text().unwrap()).unwrap();
            (socket, frame)
        };
        log.publish(EVENTS[0], json!({"packet_count":1}));
        let (mut a, initial) = read();
        let (b, second) = read();
        assert_eq!(initial["events"], second["events"]);
        assert_eq!(initial["events"][0][1]["packet_count"], 1);
        drop(b);
        log.publish(EVENTS[1], json!({"packet_count":2}));
        let live: Value = serde_json::from_str(a.read().unwrap().to_text().unwrap()).unwrap();
        assert_eq!(live["first"], 1);
        assert_eq!(read().1["events"].as_array().unwrap().len(), 2);
        log.publish(EVENTS[2], json!({}));
        let reset = read().1;
        assert_eq!(reset["first"], 2);
        assert_eq!(reset["events"][0][0], EVENTS[2]);
    }

    #[test]
    fn demo_reaches_two_websocket_clients() {
        use crate::app::demo_flight::{self, END};
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let endpoint = format!("ws://{}", listener.local_addr().unwrap());
        let log = Arc::new(Feed::default());
        let server = log.clone();
        thread::spawn(move || serve(listener, server));
        let connect = || tungstenite::connect(endpoint.as_str()).unwrap().0;
        let readers = [connect(), connect()];
        {
            let mut history = log.history.lock().unwrap();
            history.record(EVENTS[2], json!({"demo_offset":27}));
            for tick in 0..=END {
                if let Some(c) = demo_flight::container(tick) {
                    history.record(EVENTS[0], json!(c));
                }
                if let Some(p) = demo_flight::pocket(tick) {
                    history.record(EVENTS[1], json!(p));
                }
            }
        }
        log.changed.notify_all();
        for mut socket in readers {
            let mut events = Vec::new();
            for _ in 0..9 {
                let frame: Value =
                    serde_json::from_str(socket.read().unwrap().to_text().unwrap()).unwrap();
                assert_eq!(frame["first"], events.len());
                events.extend(frame["events"].as_array().unwrap().iter().cloned());
                if events.len() >= 714 {
                    break;
                }
            }
            assert_eq!(events.len(), 714);
            assert_eq!(events[0][1]["demo_offset"], 27);
            assert_eq!(events[1][1]["id"], "4093C");
            assert_eq!(events[713][1]["id"], "4093P");
            assert_eq!(events[713][1]["altitude"], 0.);
        }
    }

    #[test]
    fn rust_client_receives_live_updates_and_returns_stats() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let feed = Arc::new(Feed::default());
        let server = feed.clone();
        thread::spawn(move || serve(listener, server));
        let (tx, rx) = std::sync::mpsc::channel();
        thread::spawn(move || {
            super::super::network::receive(addr, "pocketqube", 0, |frame| {
                let done = frame["events"].as_array().unwrap().len() > 0;
                tx.send(frame).unwrap();
                !done
            })
        });
        let first = rx.recv_timeout(Duration::from_secs(3)).unwrap();
        assert!(first["events"].as_array().unwrap().is_empty());
        feed.publish(EVENTS[1], json!({"packet_count":42}));
        let live = rx.recv_timeout(Duration::from_secs(3)).unwrap();
        assert_eq!(live["events"][0][1]["packet_count"], 42);
        assert!(live["events"][0][2].is_number());
        for _ in 0..100 {
            if super::super::network::command("NET STATS")
                .unwrap()
                .contains("pocketqube")
            {
                return;
            }
            thread::sleep(Duration::from_millis(10));
        }
        panic!("client report missing");
    }
}
