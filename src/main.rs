//! Entry point server lokal ZhaaMon.

use std::net::IpAddr;
use std::time::Duration;

use zhaamon_server::config::{arg_value, set_attempt_timeout_secs, REQUEST_TIMEOUT};
use zhaamon_server::routes;
use zhaamon_server::state::AppState;

#[tokio::main]
async fn main() {
    let bind = arg_value("--bind", "127.0.0.1")
        .parse::<IpAddr>()
        .expect("--bind harus alamat IP loopback (127.0.0.1 atau ::1)");
    assert!(
        bind.is_loopback(),
        "--bind harus alamat IP loopback (127.0.0.1 atau ::1)"
    );
    let port = arg_value("--port", "8788")
        .parse::<u16>()
        .expect("--port harus angka");
    let request_timeout = Duration::from_secs(
        arg_value("--request-timeout", &REQUEST_TIMEOUT.as_secs().to_string())
            .parse::<u64>()
            .expect("--request-timeout harus angka detik"),
    );
    let attempt_timeout_secs: u64 = arg_value("--attempt-timeout", "20")
        .parse::<u64>()
        .expect("--attempt-timeout harus angka detik");
    set_attempt_timeout_secs(attempt_timeout_secs);

    let state = AppState::new();
    let listener = tokio::net::TcpListener::bind((bind, port))
        .await
        .unwrap_or_else(|e| panic!("gagal bind {bind}:{port}, {e}"));
    let local_addr = listener.local_addr().expect("alamat server tidak tersedia");
    let port = local_addr.port();

    let app = routes::build_router(state, port, request_timeout);
    println!(
        "ZhaaMon v{} berjalan di http://{local_addr}",
        env!("CARGO_PKG_VERSION")
    );

    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await
        .expect("server error");
}

async fn shutdown_signal() {
    let ctrl_c = async {
        tokio::signal::ctrl_c().await.ok();
    };

    #[cfg(unix)]
    let terminate = async {
        tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
            .expect("gagal install signal handler")
            .recv()
            .await;
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }
    println!("menerima sinyal shutdown, menghentikan server...");
}
