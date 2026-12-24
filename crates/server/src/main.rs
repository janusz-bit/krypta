//! Serwer gry na localhoście: strona, WebSocket dla przeglądarki i MCP dla agenta.

mod agent;
mod table;

use agent::Agent;
use axum::Router;
use axum::extract::State;
use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::http::{HeaderMap, HeaderValue, StatusCode, Uri, header};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use krypta_core::protocol::{ToClient, ToServer};
use rmcp::transport::streamable_http_server::session::local::LocalSessionManager;
use rmcp::transport::streamable_http_server::{StreamableHttpServerConfig, StreamableHttpService};
use std::path::PathBuf;
use std::sync::Arc;
use table::Table;
use tokio::sync::broadcast::error::RecvError;
use tower_http::services::ServeDir;
use tower_http::set_header::SetResponseHeaderLayer;

const FIRST_MISSION: &str = "krypta-strozow";

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = std::env::var_os("KRYPTA_ROOT").map_or_else(|| PathBuf::from("."), PathBuf::from);
    let port: u16 = std::env::var("KRYPTA_PORT").ok().map_or(Ok(8787), |p| p.parse())?;
    let table = Arc::new(Table::open(root.join("missions"), FIRST_MISSION)?);

    let seat = table.clone();
    // Pusta lista źródeł odrzuca żądania ze stron WWW; agenci nie wysyłają nagłówka Origin.
    let config = StreamableHttpServerConfig::default().enforce_origin_validation();
    let stop = config.cancellation_token.clone();
    let mcp = StreamableHttpService::new(
        move || Ok(Agent::new(seat.clone())),
        Arc::new(LocalSessionManager::default()),
        config,
    );

    let app = Router::new()
        .route("/ws", get(upgrade))
        .with_state(table)
        .nest_service("/mcp", mcp)
        .fallback_service(ServeDir::new(root.join("dist")).precompressed_gzip())
        // Przeglądarka ma pytać o świeżość plików: stara gra z nowym serwerem liczyłaby inaczej.
        .layer(SetResponseHeaderLayer::if_not_present(header::CACHE_CONTROL, HeaderValue::from_static("no-cache")));

    let listener = tokio::net::TcpListener::bind(("127.0.0.1", port)).await?;
    println!("Gra:  http://localhost:{port}\nMCP:  http://localhost:{port}/mcp");
    axum::serve(listener, app)
        .with_graceful_shutdown(async move {
            let _ = tokio::signal::ctrl_c().await;
            stop.cancel();
        })
        .await?;
    Ok(())
}

async fn upgrade(State(table): State<Arc<Table>>, headers: HeaderMap, ws: WebSocketUpgrade) -> Response {
    // Przeglądarka pozwala każdej stronie otworzyć WebSocket do localhosta, więc źródło sprawdza serwer.
    if !local_origin(&headers) {
        return StatusCode::FORBIDDEN.into_response();
    }
    ws.on_upgrade(move |socket| async move {
        // Błąd wysyłki oznacza zamkniętą kartę; nie ma komu go zgłosić.
        let _ = serve(socket, table).await;
    })
}

fn local_origin(headers: &HeaderMap) -> bool {
    let origin = headers.get(header::ORIGIN).and_then(|o| o.to_str().ok()).and_then(|o| o.parse::<Uri>().ok());
    origin.is_some_and(|o| matches!(o.host(), Some("localhost" | "127.0.0.1" | "[::1]")))
}

async fn serve(mut socket: WebSocket, table: Arc<Table>) -> Result<(), axum::Error> {
    let (mut feed, state) = table.join();
    send(&mut socket, &table.catalogue()).await?;
    send(&mut socket, &state).await?;
    loop {
        tokio::select! {
            news = feed.recv() => match news {
                Ok(message) => send(&mut socket, &message).await?,
                // Karta nie nadążyła: zamiast luki dostaje pełny stan.
                Err(RecvError::Lagged(_)) => {
                    let state;
                    (feed, state) = table.join();
                    send(&mut socket, &state).await?;
                }
                Err(RecvError::Closed) => return Ok(()),
            },
            message = socket.recv() => match message {
                Some(Ok(Message::Text(text))) => {
                    let result = match serde_json::from_str(&text) {
                        Ok(ToServer::Command { command }) => table.apply(command).map(drop),
                        Ok(ToServer::Load { id }) => table.load(&id).and_then(|m| table.start(m, None)).map(drop),
                        Ok(ToServer::Restart) => table.restart().map(drop),
                        Ok(ToServer::Resync) => {
                            let state;
                            (feed, state) = table.join();
                            send(&mut socket, &state).await?;
                            Ok(())
                        }
                        Err(error) => Err(error.to_string()),
                    };
                    if let Err(error) = result {
                        send(&mut socket, &ToClient::Rejected { error }).await?;
                    }
                }
                Some(Ok(Message::Close(_))) | None => return Ok(()),
                Some(Ok(_)) => {}
                Some(Err(error)) => return Err(error),
            },
        }
    }
}

async fn send(socket: &mut WebSocket, message: &ToClient) -> Result<(), axum::Error> {
    let text = serde_json::to_string(message).map_err(axum::Error::new)?;
    socket.send(text.into()).await
}
