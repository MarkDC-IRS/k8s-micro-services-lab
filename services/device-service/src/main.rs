use axum::{routing::get,Json, Router};
use serde::Serialize
;

#[derive(Serialize)]
struct Device{
    id:u32,
    name: String,
    status: String
}

async fn get_devices() -> Json<Vec<Device>> {
    Json(vec![
        Device{
            id: 1,
            name: "solar-inv-01".to_string(),
            status: "online".to_string(),
        },
        Device{
            id: 2,
            name: "battery-01".to_string(),
            status: "online".to_string(),
        }, 

    ])

}

#[tokio::main]
async fn main() {
    let app = Router::new().route("/devices", get(get_devices));
    
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3001")
    .await
    .expect("Failed to bind to port 3001");

    println!("Device Service is listening on port 3001");

    axum::serve(listener, app)
    .await
    .expect("server failed");

}
