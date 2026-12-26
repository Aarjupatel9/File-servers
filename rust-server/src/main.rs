mod config;
mod error;
mod handlers;
mod services;
mod templates;
mod utils;

use actix_web::{middleware, web, App, HttpServer};
use log::info;
use std::net::{IpAddr, Ipv4Addr};

/// IPv4 addresses other devices might reach this machine on
fn network_addresses() -> Vec<Ipv4Addr> {
    local_ip_address::list_afinet_netifas()
        .unwrap_or_default()
        .into_iter()
        .filter_map(|(_, ip)| match ip {
            IpAddr::V4(v4) if v4.is_private() => Some(v4),
            _ => None,
        })
        .collect()
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    // Initialize environment
    dotenvy::dotenv().ok();
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();

    // Load configuration
    let config = config::Config::from_env();

    // Ensure upload directory exists
    services::storage::ensure_upload_dir(&config.upload_dir)?;

    info!("Starting server at http://localhost:{}", config.port);
    for ip in network_addresses() {
        info!("On other devices, open http://{}:{}", ip, config.port);
    }
    info!("Upload directory: {}", config.upload_dir.display());
    let port = config.port;

    // Start HTTP server
    HttpServer::new(move || {
        App::new()
            .app_data(web::Data::new(config.clone()))
            // Enable logger middleware
            .wrap(middleware::Logger::default())
            // Register services
            .configure(handlers::config)
    })
    .bind(("0.0.0.0", port))?
    .run()
    .await
}
