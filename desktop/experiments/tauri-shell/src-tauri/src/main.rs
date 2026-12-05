use std::io::{BufRead, BufReader, Write};
use std::process::{Child, Command, Stdio};
use std::sync::Mutex;
use tauri::path::BaseDirectory;
use tauri::{Manager, WebviewUrl, WebviewWindowBuilder};

struct SidecarState(Mutex<Option<Child>>);

fn token(len: usize, seed: u64) -> String {
    const HEX: &[u8] = b"0123456789abcdef";
    let mut x = seed | 1;
    let mut s = String::with_capacity(len);
    for _ in 0..len {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        s.push(HEX[(x % 16) as usize] as char);
    }
    s
}

fn resolve_sidecar(app: &tauri::App) -> String {
    if let Ok(p) = std::env::var("QONE_SIDECAR") {
        return p;
    }
    app.path()
        .resolve("sidecar/qone-life-sidecar/qone-life-sidecar", BaseDirectory::Resource)
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_else(|_| "qone-life-sidecar".into())
}

fn main() {
    let app = tauri::Builder::default()
        .manage(SidecarState(Mutex::new(None)))
        .setup(|app| {
            let bin = resolve_sidecar(app);
            let cap = token(48, 0x9e3779b97f4a7c15 ^ std::process::id() as u64);
            let ctl = token(48, 0x2545f4914f6cdd1d ^ std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos() as u64);
            let mut child = Command::new(&bin)
                .arg("--data-dir")
                .arg("/tmp/qone-tauri-spike-data")
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .stderr(Stdio::inherit())
                .spawn()
                .map_err(|e| format!("sidecar spawn failed: {bin}: {e}"))?;
            {
                let stdin = child.stdin.as_mut().expect("stdin");
                writeln!(stdin, "{{\"capability\":\"{cap}\",\"control\":\"{ctl}\"}}")?;
                stdin.flush()?;
            }
            let stdout = child.stdout.take().expect("stdout");
            let mut reader = BufReader::new(stdout);
            let mut line = String::new();
            reader.read_line(&mut line)?;
            let ready: serde_json::Value = serde_json::from_str(line.trim())
                .map_err(|e| format!("bad ready line: {line:?}: {e}"))?;
            let port = ready.get("port").and_then(|v| v.as_u64())
                .ok_or_else(|| format!("no port in ready line: {line:?}"))?;
            *app.state::<SidecarState>().0.lock().unwrap() = Some(child);

            let script = format!(
                "(function(){{const C={cap:?}; const of=window.fetch; window.fetch=function(i,init){{init=init||{{}}; const u=typeof i==='string'?i:(i&&i.url)||''; const h=new Headers(init.headers||{{}}); if(u.indexOf('/api')!==-1){{h.set('x-qone-capability',C);}} init.headers=h; return of(i,init);}};}})();"
            );
            let url = format!("http://127.0.0.1:{port}/");
            let win = WebviewWindowBuilder::new(app, "main", WebviewUrl::External(url.parse()?))
                .title("Q-One")
                .inner_size(1200.0, 800.0)
                .initialization_script(&script)
                .build()?;
            let _ = win.show();
            Ok(())
        })
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::Destroyed = event {
                if let Some(mut child) = window.app_handle().state::<SidecarState>().0.lock().unwrap().take() {
                    let _ = child.kill();
                    let _ = child.wait();
                }
            }
        })
        .build(tauri::generate_context!())
        .expect("error while building tauri application");
    app.run(|_, _| {});
}
