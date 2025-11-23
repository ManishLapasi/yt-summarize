use axum::{
    extract::{Json, State}, http::StatusCode, response::IntoResponse
};
use lettre::{message::header::ContentType, AsyncSmtpTransport, AsyncTransport, Message, Tokio1Executor};
use serde::{Serialize, Deserialize};

#[derive(Debug, Deserialize)]
pub struct EmailRequest {
    username: String,
    email: String,
    subject: String,
    body: String
}

#[derive(Clone)]
pub struct AppState {
    pub from_email: String,
    pub sender: AsyncSmtpTransport<Tokio1Executor>
}

pub async fn send_email (
    State(app_state): State<AppState> ,
    Json(payload): Json<EmailRequest>
) -> impl IntoResponse {

    println!("Received request to send email...");
    let email = Message::builder()
        .from(app_state.from_email.parse().unwrap())
        .reply_to(app_state.from_email.parse().unwrap())
        .to(payload.email.parse().unwrap())
        .subject(&payload.subject)
        .header(ContentType::TEXT_PLAIN)
        .body(String::from(&payload.body));

    match app_state.sender.send(email.unwrap()).await {
        Ok(_) => return (StatusCode::OK, "Sent email!"),
        Err(e) => {
            println!("Error while sending email {}", e);
            return (StatusCode::INTERNAL_SERVER_ERROR, "An unexplainable error occurred while sending the email, contact the administrator");
        }
    }
}
