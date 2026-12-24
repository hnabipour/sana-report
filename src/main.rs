use axum::{Router, routing::get};

mod controllers;
mod services;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let app_router = Router::new().route(
        "/sana/report",
        get(controllers::report_controller::get_sana_report),
    );
    let listener = tokio::net::TcpListener::bind("0.0.0.0:8090").await?;
    axum::serve(listener, app_router).await?;
    Ok(())
}
