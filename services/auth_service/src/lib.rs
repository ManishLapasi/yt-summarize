use std::{
    fs::{read_to_string, File}, io::{BufReader, Error, ErrorKind, Result}
};
use axum::{
    http::StatusCode, 
    response::IntoResponse, 
    extract::{Extension, Json},
    debug_handler,
};
use rustls::RootCertStore;
use rustls_pemfile::certs as rustls_pemfile_certs;
use tokio_postgres::Client;
use deadpool_postgres::Pool;
use anyhow::{
    Context, 
    Result as AnyhowResult
};
use serde::Deserialize;
use bcrypt::{hash as bcrypt_hash, DEFAULT_COST};
use rand_distr::Alphanumeric;
use rand::{distr::SampleString, rng};
use uuid::Uuid;

#[derive(Debug, Deserialize)]
pub struct CreateUserRequest {
    username: String,
    password: String,
    email: String
}

#[derive(Debug, Deserialize)]
pub struct VerifyUserRequest {
    username: String,
    token: String
}

#[derive(Debug, Deserialize)]
pub struct UpdateUserPasswordRequest {
    username: String,
    password: String
}

pub fn load_certs(path: &str) -> Result<RootCertStore>  {
    let mut cert_store = RootCertStore::empty();
    let mut reader = BufReader::new(File::open(path)?);
    let certs = rustls_pemfile_certs(&mut reader)
        .collect::<Result<Vec<_>>>()
        .map_err(|e| Error::new(ErrorKind::InvalidData, e.to_string()))?;
    let (added, ignored) = cert_store.add_parsable_certificates(certs.iter().cloned());
    println!("Added {} Ignored {} from {}", added, ignored, path);
    match added {
        0 => return Err(Error::new(
                ErrorKind::InvalidData,
                "No certs found".to_string()
            )),
        _ => Ok(cert_store)
    }
}

pub async fn exec_sql_file(client: &Client, path: &str) -> AnyhowResult<()> {
    let sql_script = read_to_string(path)
        .with_context(|| format!("Failed to read SQL file at {}", path))?;
    client.batch_execute(&sql_script).await?;
    Ok(())
}

pub fn generate_random_token(length: usize) -> String {
    let mut rng = rng();
    return Alphanumeric.sample_string(&mut rng, length);
}

#[debug_handler]
pub async fn create_user(
    Extension(pool): Extension<Pool>,
    Json(payload): Json<CreateUserRequest>
) -> impl IntoResponse {
    println!("Creating user...");
    let mut client = pool.get().await.expect("Error while getting from pool");
    match client
        .query("Select 1 from users where username = $1", &[&payload.username])
        .await {
            Ok(rows) => {
                if !rows.is_empty() {
                    return (StatusCode::EXPECTATION_FAILED, "An user with that username already exists!");
                }
            }
            Err(_) => {
                return (StatusCode::INTERNAL_SERVER_ERROR, "An unexplainable error occurred, contact the administrator!");
            }
    };
    println!("Hashing password...");
    let hashed_password = match bcrypt_hash(&payload.password, DEFAULT_COST) {
        Ok(hashed_val) => hashed_val,
        Err(_) => {
            eprintln!("An error occured while hashing");
            return (StatusCode::INTERNAL_SERVER_ERROR, "An unexplainable error occurred, contact the administrator");
        }
    };
    println!("Initializing transaction handler...");
    let transaction = match client.transaction().await {
        Ok(tx) => tx,
        Err(e) => {
            eprintln!("Failed to start transaction: {}", e);
            return (StatusCode::INTERNAL_SERVER_ERROR, "An unexplainable error occurred, contact the administrator");
        }
    };
    println!("Updating database...");
    let user_id: Uuid = match transaction
        .query_one("Insert into users (username, email, password_hash) values ($1, $2, $3) returning user_id", &[&payload.username, &payload.email, &hashed_password])
        .await {
        Ok(row) => row.get("user_id"),
        Err(e) => {
            eprintln!("{}", e);
            return (StatusCode::INTERNAL_SERVER_ERROR, "An unexplainable error occurred, contact the administrator");       
        }
    };
    println!("Generating token...");
    let token = generate_random_token(8);
    println!("Updating database...");
    match transaction
        .execute("Insert into verification_tokens (user_id, token) values ($1, $2)", &[&user_id, &token])
        .await {
        Ok(_) => {},
        Err(_) => {
            return (StatusCode::INTERNAL_SERVER_ERROR, "An unexplainable error occurred, contact the administrator");
        }
    };
    println!("Commiting transaction...");
    match transaction.commit().await {
        Ok(_) => {},
        Err(_) => {
            return (StatusCode::INTERNAL_SERVER_ERROR, "An unexplainable error occurred, contact the administrator");
        }
    }
    println!("Created user!");
    return (StatusCode::OK, "Created user!");
}

#[axum::debug_handler]
pub async fn verify_user( 
    Extension(pool): Extension<Pool>,
    Json(payload): Json<VerifyUserRequest> 
) -> impl IntoResponse {
    println!("Verifying user...");
    let client = pool.get().await.expect("Error getting from pool");
    match client.query(
        "SELECT 1
        FROM
            verification_tokens t
        JOIN
            users u ON t.user_id = u.user_id
        WHERE
            u.username = $1 AND u.is_verified = FALSE AND t.token = $2 AND t.created_at >= NOW() - INTERVAL '15 minutes'",
        &[&payload.username, &payload.token]).await {
        Ok(rows) => {
            if rows.is_empty() {
                return (StatusCode::NOT_FOUND, "That token seems incorrect, check your email!");
            }
        },
        Err(_) => {
            return (StatusCode::INTERNAL_SERVER_ERROR, "An unexplainable error occurred, contact the administrator");
        }
    }
    match client.execute("Update users set is_verified = TRUE where username = $1", &[&payload.username]).await {
        Ok(_) => {},
        Err(_) => {
            return (StatusCode::INTERNAL_SERVER_ERROR, "An unexplainable error occurred, contact the administrator");
        }
    }
    return (StatusCode::OK, "Verified user!");
}

#[axum::debug_handler]
pub async fn update_user_password(
    Extension(pool): Extension<Pool>,
    Json(payload): Json<UpdateUserPasswordRequest> 
) -> impl IntoResponse {
    println!("Updating user info (password)...");
    let client = pool.get().await.expect("Error getting from pool");
    let hashed_password = match bcrypt_hash(&payload.password, DEFAULT_COST) {
        Ok(hashed_val) => hashed_val,
        Err(_) => {
            eprintln!("An error occured while hashing");
            return (StatusCode::INTERNAL_SERVER_ERROR, "An unexplainable error occurred, contact the administrator");
        }
    };
    match client.execute("Update users set password_hash = $1 where username = $2", &[&hashed_password, &payload.username]).await {
        Ok(_) => {},
        Err(_) => {
            return (StatusCode::INTERNAL_SERVER_ERROR, "An unexplainable error occurred, contact the administrator");
        }
    }
    return (StatusCode::OK, "Updated user!");
}
