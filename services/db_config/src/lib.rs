use std::{fs::{File, read_to_string}, io::{Result, Error, ErrorKind, BufReader}};
use rustls::RootCertStore;
use tokio_postgres::Client;
use anyhow::{Context, Result as AnyhowResult};

pub fn load_certs(path: &str) -> Result<RootCertStore>  {
    let mut cert_store = RootCertStore::empty();
    let mut reader = BufReader::new(File::open(path)?);
    let certs = rustls_pemfile::certs(&mut reader)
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
