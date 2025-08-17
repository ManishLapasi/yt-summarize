use std::env;
use axum::{routing, serve, Router};
use dotenvy::from_filename;
use anyhow::{Context, Result as AnyhowResult};
use email_service::{send_email, AppState};
use lettre::{
    transport::smtp::{authentication::{Credentials, Mechanism}, AsyncSmtpTransport, client::{Tls, TlsParameters}},
    Tokio1Executor
};


#[tokio::main]
async fn main() -> AnyhowResult<()> {
    from_filename("src/config/.env")
        .with_context(|| format!("Error while reading from env file"))?;

    let smtp_server: String = env::var("smtp_server")
        .with_context(|| format!("Key `smtp_server` not found in .env file"))?;
    let smtp_username: String = env::var("smtp_username")
        .with_context(|| format!("Key `smtp_username` not found in .env file"))?;
    let smtp_password: String = env::var("smtp_password")
        .with_context(|| format!("Key `smtp_password` not found in .env file"))?;
    let from_email: String = env::var("from_email")
        .with_context(|| format!("Key `from_email` not found in .env file"))?;
    let smtp_tls_config = TlsParameters::builder(smtp_server.to_owned()).build()?;

    println!("Connecting to smtp server...");
    let sender: AsyncSmtpTransport<Tokio1Executor> = AsyncSmtpTransport::<Tokio1Executor>::relay(&smtp_server)?
        .credentials(Credentials::new(
            smtp_username.to_owned(),
            smtp_password.to_owned()
        ))
        .authentication(vec![Mechanism::Plain])
        .tls(Tls::Wrapper(smtp_tls_config))
        .build();
    match sender.test_connection().await {
        Ok(_) => {
            println!("Connected!");
        }
        Err(e) => {
            println!("Error while connecting to the SMTP server, {}", e);
            return Err(e.into());
        }
    }
    let app = Router::new()
        .route("/", routing::get(|| async {"Hello world!"}))
        .route("/mail/send", routing::post(send_email))
        .with_state(AppState{from_email, sender});
    let listener = tokio::net::TcpListener::bind("0.0.0.0:4000").await.unwrap();
    serve(listener, app).await.unwrap();
    Ok(())
}
