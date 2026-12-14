
use axum::{
    http::StatusCode,
    routing::get,
    Json,
    Router,
};
use serde_json::Value;

async fn get_status() -> Json<Value> {
    Json(serde_json::json!({
        "service": "monitoring-service",
        "status": "online"
    }))
}

async fn get_devices() -> Result<Json<Value>, StatusCode> {
    let device_service_url = std::env::var("DEVICE_SERVICE_URL")
        .unwrap_or_else(|_| "http://localhost:3001".to_string());

let url = format!(
    "{}/devices",
    device_service_url.trim_end_matches('/')
);

eprintln!("Calling device service at: {url}");

let client = reqwest::Client::new();

let response = client
    .get(&url)
    .send()
    .await
    .map_err(|err| {
        eprintln!("Device service request failed: {err:#?}");
        StatusCode::BAD_GATEWAY
    })?;

    if !response.status().is_success() {
        eprintln!("Device service returned: {}", response.status());
        return Err(StatusCode::BAD_GATEWAY);
    }

    let devices = response
        .json::<Value>()
        .await
        .map_err(|err| {
            eprintln!(
                "Failed to contact device service: {err:#?}"
            );
            StatusCode::BAD_GATEWAY
        })?;

    Ok(Json(devices))
}

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/status", get(get_status))
        .route("/devices", get(get_devices));

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3002")
        .await
        .expect("Failed to bind to port 3002");

    println!("Monitoring Service is listening on port 3002");

    axum::serve(listener, app)
        .await
        .expect("Server failed");
}
