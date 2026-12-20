//! Entrypoint server Prestasi & Inovasi M. Yais.

use std::{
    env,
    io::{Read, Write},
    net::{SocketAddr, TcpStream},
    path::PathBuf,
    process::ExitCode,
    time::Duration,
};

use prestasi_inovasi_personal::build_router;

const SERVICE_NAME: &str = "prestasi-inovasi-personal";
const DEFAULT_PORT: u16 = 8080;

#[tokio::main]
async fn main() -> ExitCode {
    let port = env::var("PORT")
        .ok()
        .and_then(|value| value.parse::<u16>().ok())
        .unwrap_or(DEFAULT_PORT);

    if env::args().skip(1).any(|arg| arg == "--healthcheck") {
        return healthcheck(port);
    }

    let static_dir = PathBuf::from(env::var("STATIC_DIR").unwrap_or_else(|_| "public".to_string()));
    let version = env::var("APP_VERSION").unwrap_or_else(|_| env!("CARGO_PKG_VERSION").to_string());

    if !static_dir.join("index.html").is_file() {
        eprintln!(
            "[{SERVICE_NAME}] STATIC_DIR {} tidak berisi index.html. Jalankan `zola build` terlebih dahulu.",
            static_dir.display()
        );
        return ExitCode::FAILURE;
    }

    let address = SocketAddr::from(([0, 0, 0, 0], port));
    let listener = match tokio::net::TcpListener::bind(address).await {
        Ok(listener) => listener,
        Err(error) => {
            eprintln!("[{SERVICE_NAME}] Gagal bind ke {address}: {error}");
            return ExitCode::FAILURE;
        }
    };

    println!(
        "[{SERVICE_NAME}] v{version} melayani {} di http://{address}",
        static_dir.display()
    );

    let app = build_router(static_dir, &version);
    match axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await
    {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("[{SERVICE_NAME}] Server berhenti: {error}");
            ExitCode::FAILURE
        }
    }
}

/// Dipakai oleh `HEALTHCHECK` Docker: GET /healthz di localhost:$PORT.
fn healthcheck(port: u16) -> ExitCode {
    let address = SocketAddr::from(([127, 0, 0, 1], port));
    let timeout = Duration::from_secs(3);

    let mut stream = match TcpStream::connect_timeout(&address, timeout) {
        Ok(stream) => stream,
        Err(error) => {
            eprintln!("[{SERVICE_NAME}] healthcheck: gagal terhubung ke {address}: {error}");
            return ExitCode::FAILURE;
        }
    };

    let _ = stream.set_read_timeout(Some(timeout));
    let _ = stream.set_write_timeout(Some(timeout));

    let request = format!(
        "GET /healthz HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nConnection: close\r\nUser-Agent: {SERVICE_NAME}-healthcheck\r\n\r\n"
    );
    if let Err(error) = stream.write_all(request.as_bytes()) {
        eprintln!("[{SERVICE_NAME}] healthcheck: gagal mengirim permintaan: {error}");
        return ExitCode::FAILURE;
    }

    let mut response = String::new();
    if let Err(error) = stream.read_to_string(&mut response) {
        eprintln!("[{SERVICE_NAME}] healthcheck: gagal membaca respons: {error}");
        return ExitCode::FAILURE;
    }

    if response.starts_with("HTTP/1.1 200") || response.starts_with("HTTP/1.0 200") {
        ExitCode::SUCCESS
    } else {
        eprintln!(
            "[{SERVICE_NAME}] healthcheck: status tidak sehat: {}",
            response.lines().next().unwrap_or("<kosong>")
        );
        ExitCode::FAILURE
    }
}

async fn shutdown_signal() {
    let ctrl_c = async {
        let _ = tokio::signal::ctrl_c().await;
    };

    #[cfg(unix)]
    let terminate = async {
        if let Ok(mut signal) =
            tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
        {
            signal.recv().await;
        }
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }
}
