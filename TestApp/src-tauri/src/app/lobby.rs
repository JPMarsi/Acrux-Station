use super::lan;
use serde_json::{json, Value};
use std::{
    net::{Ipv4Addr, TcpListener, UdpSocket},
    sync::Mutex,
    time::{Duration, Instant},
};
use tauri::{AppHandle, Manager};

pub(super) const PORT: u16 = 38027;
const VIEWS: [&str; 2] = ["pocketqube", "flight"];
static ROOM: Mutex<Option<Room>> = Mutex::new(None);

struct Slot {
    id: String,
    name: String,
    last: Instant,
}
#[derive(Default)]
struct Room {
    slots: [Option<Slot>; 2],
    started: bool,
    launching: bool,
    server: Option<TcpListener>,
}

impl Room {
    fn expire(&mut self) {
        if self.started || self.launching {
            return;
        }
        for slot in &mut self.slots {
            if slot
                .as_ref()
                .is_some_and(|s| s.id != "local" && s.last.elapsed() > Duration::from_secs(4))
            {
                *slot = None;
            }
        }
    }
    fn reserve(&mut self, id: &str, name: &str, view: &str) {
        self.expire();
        if self.started || self.launching {
            return;
        }
        for (i, s) in self.slots.iter_mut().enumerate() {
            if s.as_ref().is_some_and(|p| p.id == id) && (id != "local" || VIEWS[i] == view) {
                *s = None;
            }
        }
        if let Some(index) = VIEWS.iter().position(|v| *v == view) {
            self.slots[index].get_or_insert_with(|| Slot {
                id: id.into(),
                name: name.chars().take(32).collect(),
                last: Instant::now(),
            });
        }
    }
    fn snapshot(&self, id: &str) -> Value {
        let mut result =
            json!({"protocol":"acrux-1","started":self.started,"mine":"","host":computer()});
        for (i, view) in VIEWS.iter().enumerate() {
            if let Some(p) = &self.slots[i] {
                result[*view] = json!({"name":p.name,"local":p.id=="local"});
                if p.id == id {
                    result["mine"] = json!(view);
                }
            }
        }
        result
    }
}
fn computer() -> String {
    std::env::var("COMPUTERNAME").unwrap_or_else(|_| "ACRUX".into())
}

fn answer(socket: UdpSocket) {
    let mut buf = [0; 1024];
    loop {
        let packet = socket.recv_from(&mut buf);
        let mut guard = ROOM.lock().unwrap();
        let Some(room) = guard.as_mut() else { break };
        let Ok((size, peer)) = packet else { continue };
        if &buf[..size] == b"ACRUX-RTT" {
            let _ = socket.send_to(b"ACRUX-RTT", peer);
            continue;
        }
        let Ok(req) = serde_json::from_slice::<Value>(&buf[..size]) else {
            continue;
        };
        let Some(id) = req["id"].as_str() else {
            continue;
        };
        if req["protocol"] != "acrux-1" || id.len() != 36 {
            continue;
        }
        room.reserve(
            id,
            req["name"].as_str().unwrap_or("PC"),
            req["view"].as_str().unwrap_or(""),
        );
        let _ = socket.send_to(room.snapshot(id).to_string().as_bytes(), peer);
    }
}

#[tauri::command]
pub fn host_room(action: String, view: String) -> Result<Value, String> {
    let mut guard = ROOM.lock().unwrap();
    if action == "cancel" {
        *guard = None;
        #[cfg(windows)]
        super::wifi::stop();
        return Ok(Value::Null);
    }
    if action == "create" && guard.is_none() {
        let socket = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, PORT))
            .map_err(|e| format!("UDP {PORT} · {e}"))?;
        socket
            .set_read_timeout(Some(Duration::from_millis(150)))
            .map_err(|e| e.to_string())?;
        let server = TcpListener::bind((Ipv4Addr::UNSPECIFIED, 8080))
            .map_err(|e| format!("TCP 8080 · {e}"))?;
        *guard = Some(Room {
            server: Some(server),
            ..Room::default()
        });
        std::thread::spawn(move || answer(socket));
    }
    let room = guard.as_mut().ok_or("Sala cerrada")?;
    room.expire();
    if action == "toggle" {
        let i = VIEWS
            .iter()
            .position(|v| *v == view)
            .ok_or("Vista inválida")?;
        match &room.slots[i] {
            Some(p) if p.id == "local" => room.slots[i] = None,
            None => room.reserve("local", &computer(), &view),
            _ => return Err("Esta vista ya tiene equipo".into()),
        }
    }
    let mut status = room.snapshot("local");
    #[cfg(windows)]
    if action == "create" || action == "addresses" {
        status["ips"] = json!(super::wifi::addresses());
    }
    Ok(status)
}

#[tauri::command]
pub async fn probe_room(ip: String, id: String, view: String) -> Result<Value, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let addr = if ip.is_empty() {
            Ipv4Addr::BROADCAST
        } else {
            ip.parse().map_err(|_| "Revisá la IP")?
        };
        let socket = UdpSocket::bind("0.0.0.0:0").map_err(|e| e.to_string())?;
        socket.set_broadcast(true).map_err(|e| e.to_string())?;
        socket
            .set_read_timeout(Some(Duration::from_millis(550)))
            .map_err(|e| e.to_string())?;
        let req = json!({"protocol":"acrux-1","id":id,"name":computer(),"view":view});
        socket
            .send_to(req.to_string().as_bytes(), (addr, PORT))
            .map_err(|e| e.to_string())?;
        let mut buf = [0; 2048];
        let (n, peer) = socket
            .recv_from(&mut buf)
            .map_err(|_| "Buscando estación…")?;
        let mut reply: Value =
            serde_json::from_slice(&buf[..n]).map_err(|_| "Respuesta inválida")?;
        if reply["protocol"] != "acrux-1"
            || (!addr.is_broadcast() && peer.ip() != addr)
            || peer.port() != PORT
        {
            return Err("Otra estación".to_string());
        }
        reply["ip"] = json!(peer.ip().to_string());
        Ok(reply)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn enter_station(
    app: AppHandle,
    mode: String,
    ip: String,
    view: String,
) -> Result<(), String> {
    let mut views = vec!["container"];
    match mode.as_str() {
        "client" if VIEWS.contains(&view.as_str()) => {
            let addr = ip.parse::<Ipv4Addr>().map_err(|_| "IP inválida")?;
            *app.state::<lan::Endpoint>().0.lock().unwrap() = Some((addr, 8080).into());
            views = vec![&view];
        }
        "host" => {
            let mut guard = ROOM.lock().unwrap();
            let room = guard.as_mut().ok_or("Sin sala")?;
            room.expire();
            for (i, s) in room.slots.iter().enumerate() {
                if s.as_ref().ok_or("Faltan vistas por asignar")?.id == "local" {
                    views.push(VIEWS[i]);
                }
            }
            room.launching = true;
            super::setup(&app);
            if let Some(listener) = room.server.take() {
                lan::start_server(&app, listener);
            }
        }
        "benchmark" => {
            super::network::BENCHMARK.store(true, std::sync::atomic::Ordering::SeqCst);
            views = vec!["pocketqube"];
        }
        "local" => {
            super::setup(&app);
            views.extend(VIEWS);
        }
        _ => return Err("Selección inválida".into()),
    }
    let opened = lan::open_views(&app, &views);
    if mode == "host" {
        if let Some(room) = ROOM.lock().unwrap().as_mut() {
            room.launching = false;
            room.started = opened.is_ok();
        }
    }
    opened.map_err(|e| e.to_string())?;
    if let Some(window) = app.get_webview_window("setup") {
        window.destroy().map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
pub async fn setup_wifi(ssid: String, key: String, host: bool) -> Result<(), String> {
    #[cfg(windows)]
    {
        super::wifi::setup_wifi(ssid, key, host).await
    }
    #[cfg(not(windows))]
    {
        let _ = (ssid, key, host);
        Err("Usá una LAN existente en este sistema".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exclusive_assignments_expire_until_launch() {
        let mut r = Room::default();
        r.reserve("a", "PC1", "pocketqube");
        r.reserve("b", "PC2", "pocketqube");
        assert_eq!(r.snapshot("b")["mine"], "");
        r.reserve("b", "PC2", "flight");
        assert_eq!(r.snapshot("b")["mine"], "flight");
        r.slots[0].as_mut().unwrap().last -= Duration::from_secs(5);
        r.expire();
        assert!(r.slots[0].is_none());
        r.reserve("local", "HOST", "pocketqube");
        r.launching = true;
        r.reserve("b", "PC2", "");
        assert_eq!(r.snapshot("b")["mine"], "flight");
        r.started = true;
        r.launching = false;
        assert_eq!(r.snapshot("b")["started"], true);
        assert_eq!(r.snapshot("b")["pocketqube"]["local"], true);
    }

    #[test]
    fn two_udp_clients_wait_for_the_host() {
        let socket = UdpSocket::bind("127.0.0.1:0").unwrap();
        let addr = socket.local_addr().unwrap();
        socket
            .set_read_timeout(Some(Duration::from_millis(100)))
            .unwrap();
        *ROOM.lock().unwrap() = Some(Room::default());
        let worker = std::thread::spawn(move || answer(socket));
        let query = |id: &str, view: &str| {
            let client = UdpSocket::bind("127.0.0.1:0").unwrap();
            client
                .set_read_timeout(Some(Duration::from_secs(2)))
                .unwrap();
            let payload = json!({"protocol":"acrux-1","id":id.repeat(36),"name":id,"view":view});
            client
                .send_to(payload.to_string().as_bytes(), addr)
                .unwrap();
            let mut buf = [0; 1024];
            let n = client.recv(&mut buf).unwrap();
            serde_json::from_slice::<Value>(&buf[..n]).unwrap()
        };
        assert_eq!(query("a", "pocketqube")["started"], false);
        assert_eq!(query("b", "flight")["pocketqube"]["name"], "a");
        ROOM.lock().unwrap().as_mut().unwrap().started = true;
        assert_eq!(query("a", "pocketqube")["started"], true);
        assert_eq!(query("b", "flight")["mine"], "flight");
        *ROOM.lock().unwrap() = None;
        worker.join().unwrap();
    }
}
