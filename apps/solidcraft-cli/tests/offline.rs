//! The offline edition's refusals, against the built program (OFFLINE.md).
use std::net::TcpListener;
use std::process::{Command, Stdio};

/// `mcp` in every form, the assistant benchmark and `--connect` are refused, and nothing connects
/// to an app that listens, whether it is named or found through its port file.
#[test]
fn agents_and_running_apps_are_refused_without_a_connection() {
    let dir = std::env::temp_dir().join(format!("solidcraft-offline-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let port = listener.local_addr().unwrap().port();
    std::fs::write(dir.join("current.port"), format!("{port}\n")).unwrap();
    let (address, joined) = (format!("127.0.0.1:{port}"), format!("--connect=127.0.0.1:{port}"));
    let info = dir.join("info.json").to_string_lossy().into_owned();
    for args in [
        &["mcp"][..],
        &["mcp", "--headless"],
        &["mcp", "--connect", &address],
        &["mcp", "--http", "127.0.0.1:0", "--http-info-file", &info],
        &["mcp", "install"],
        &["bench-assistant"],
        &["exec", "solid.box", "{}", "--connect", &address],
        &["exec", "solid.box", "{}", &joined],
    ] {
        let output =
            Command::new(env!("CARGO_BIN_EXE_solidcraft-cli")).args(args).env("SOLIDCRAFT_CONTROL_DIR", &dir).stdin(Stdio::null()).output().unwrap();
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(!output.status.success() && stderr.contains("offline edition"), "{args:?}: {stderr}");
        assert!(output.stdout.is_empty(), "{args:?} answered on stdout");
        assert!(listener.accept().is_err(), "{args:?} connected to the app");
    }
    assert!(!std::path::Path::new(&info).exists(), "an MCP server wrote its address");
    let _ = std::fs::remove_dir_all(&dir);
}
