use axum::{Router, routing::get};

mod controllers;
mod services;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenv::dotenv().ok();
    let server_address = std::env::var("SERVER_ADDRESS").expect("Expected server address !");
    println!("Start web server !!!");
    let app_router = Router::new().route(
        "/sana/report",
        get(controllers::report_controller::get_sana_report),
    );
    let listener = tokio::net::TcpListener::bind(&server_address).await?;
    println!("Listen on {:?}", &server_address);
    axum::serve(listener, app_router).await?;
    Ok(())
}
