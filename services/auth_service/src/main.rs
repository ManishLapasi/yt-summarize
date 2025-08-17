use std::{env, u16};
use anyhow::{Context, Result as AnyhowResult};
use auth_service::{AppState, load_certs, create_user, verify_user, update_user_password};
use rustls::ClientConfig;
use tokio_postgres::{config::SslMode, Config as TokioConfig};
use tokio_postgres_rustls::MakeRustlsConnect;
use deadpool_postgres::{Manager, ManagerConfig, Pool, RecyclingMethod};
use dotenvy::from_filename;
use axum::{routing, Router, serve};
use reqwest::Client as ReqwestClient;

#[tokio::main]
async fn main() -> AnyhowResult<()> {
    
    from_filename("src/config/.env")
        .with_context(|| format!("Error while reading from .env file"))?;
    let email_service_endpoint = env::var("email_service_endpoint")
        .with_context(|| format!("Key `email_service_endpoint` missing from .env file"))?;

    let cert_store = load_certs("src/config/ca.pem")
        .with_context(|| format!("Error while adding cert store"))
        .unwrap();

    let client_config = ClientConfig::builder()
        .with_root_certificates(cert_store)
        .with_no_client_auth();

    let connector = MakeRustlsConnect::new(
        client_config
    );

    let mut cfg = TokioConfig::new();
    cfg.host(env::var("host")
        .with_context(|| format!("Key `host` missing from .env file"))
        .unwrap());
    cfg.port(env::var("port")
        .with_context(|| format!("Key `port` missing from .env file"))
        .unwrap()
        .parse::<u16>().unwrap());
    cfg.user(env::var("user")
        .with_context(|| format!("Key `user` missing from .env file"))
        .unwrap());
    cfg.dbname(env::var("dbname")
        .with_context(|| format!("Key `dbname` missing from .env file"))
        .unwrap());
    cfg.password(env::var("password")
        .with_context(|| format!("Key `password` missing from .env file"))
        .unwrap());
    cfg.ssl_mode(SslMode::Require); 
    let manager = Manager::from_config(cfg, connector, ManagerConfig {
        recycling_method: RecyclingMethod::Fast,
    });
    println!("Creating database connections...");
    let pool = Pool::builder(manager)
        .max_size(10)
        .build()
        .expect("Failed to create connection pool");
    println!("Connected!");
    let http_client = ReqwestClient::new();
    let app = Router::new()
        .route("/", routing::get(|| async { "Hello world!" }))
        .route("/user/create", routing::post(create_user))
        .route("/user/verify", routing::post(verify_user))
        .route("/user/update_password", routing::post(update_user_password))
        .with_state(AppState { pool, email_service_endpoint, http_client });
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    serve(listener, app).await.unwrap();

    Ok(())

}
