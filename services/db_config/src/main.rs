use std::env;
use anyhow::{Context, Error, Result as AnyhowResult};
use db_config::{exec_sql_file, load_certs};
use rustls::ClientConfig;
use tokio_postgres::connect;
use tokio_postgres_rustls::MakeRustlsConnect;
use dotenvy::from_filename;

#[tokio::main]
async fn main() -> AnyhowResult<()> {
    
    from_filename("src/config/.env")
        .with_context(|| format!("Error while reading from .env file"))?;
    let connection_string = env::var("CONNECTION_STRING")
        .with_context(|| format!("Key `CONNECTION_STRING` missing from .env file"))
        .unwrap();

    let cert_store = load_certs("src/config/ca.pem")
        .with_context(|| format!("Error while adding cert store"))
        .unwrap();

    let client_config = ClientConfig::builder()
        .with_root_certificates(cert_store)
        .with_no_client_auth();

    let connector = MakeRustlsConnect::new(
        client_config
    );

    println!("Creating database connections...");

    let (client, connection) = connect(&connection_string, connector).await
        .with_context(|| format!("Error while connecting to database"))
        .unwrap();

    tokio::spawn(async move {
        if let Err(e) = connection.await {
            eprintln!("Connection error: {}", e);
        }
    });

    exec_sql_file(&client, "src/sql_scripts/initialize_schema.sql").await
        .with_context(|| format!("Error while executing file"))?;
    Ok(())

}
