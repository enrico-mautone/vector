//! Command-line entry point for the Vector service and the user helper.

use std::process::ExitCode;
use vector::{auth, db, server};

fn env_or_error(name: &str) -> Result<String, String> {
    match std::env::var(name) {
        Ok(value) if !value.is_empty() => Ok(value),
        _ => Err(format!("{name} non impostata (vedi .env)")),
    }
}

async fn create_user_command(email: &str, password: &str) -> Result<(), String> {
    let database_url = env_or_error("DATABASE_URL")?;
    let pool = db::connect(&database_url)
        .await
        .map_err(|error| error.to_string())?;
    db::init_schema(&pool)
        .await
        .map_err(|error| error.to_string())?;
    let password_hash = auth::hash_password(password)?;
    let id = uuid::Uuid::new_v4().to_string();
    db::create_user(&pool, &id, email, &password_hash)
        .await
        .map_err(|error| error.to_string())?;
    println!("Utente creato/aggiornato: {email}");
    pool.close().await;
    Ok(())
}

async fn run_server() -> Result<(), String> {
    let database_url = env_or_error("DATABASE_URL")?;
    let jwt_secret = env_or_error("JWT_SECRET")?;
    let port = std::env::var("PORT")
        .ok()
        .and_then(|value| value.parse::<u16>().ok())
        .unwrap_or(3000);
    let pool = db::connect(&database_url)
        .await
        .map_err(|error| error.to_string())?;
    db::init_schema(&pool)
        .await
        .map_err(|error| error.to_string())?;
    server::serve(pool, jwt_secret, port).await
}

fn main() -> ExitCode {
    let _ = dotenvy::dotenv();
    let args: Vec<String> = std::env::args().skip(1).collect();
    let runtime = match tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
    {
        Ok(runtime) => runtime,
        Err(error) => {
            eprintln!("Errore avvio runtime: {error}");
            return ExitCode::FAILURE;
        }
    };
    if args.first().map(String::as_str) == Some("create-user") {
        if args.len() < 3 {
            eprintln!("Uso: vector create-user <email> <password>");
            return ExitCode::FAILURE;
        }
        match runtime.block_on(create_user_command(&args[1], &args[2])) {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => {
                eprintln!("{error}");
                ExitCode::FAILURE
            }
        }
    } else {
        match runtime.block_on(run_server()) {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => {
                eprintln!("Errore inizializzazione schema DB: {error}");
                ExitCode::FAILURE
            }
        }
    }
}
