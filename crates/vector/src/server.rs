//! HTTP API and static file service. Original component C-001.
//!
//! This module reproduces the routes, request validation, JSON shapes, status
//! codes, and Italian diagnostics of the original `src/server.js` file.

use crate::auth::{self, Claims};
use crate::db;
use crate::domain::{
    self, ActionProject, Config, Gamification, Habit, HabitStatus, LogEntry, LoggedStep, Objective,
    Project, ProjectLog, Step,
};
use crate::frontend;
use crate::quote;
use axum::body::{Body, Bytes};
use axum::extract::{Query, Request, State};
use axum::http::{header, Method, StatusCode};
use axum::middleware::{self, Next};
use axum::response::Response;
use axum::routing::{get, post};
use axum::{Extension, Router};
use chrono::{Datelike, Duration, NaiveDate};
use serde::Serialize;
use serde_json::{json, Map, Value};
use sqlx::PgPool;
use std::collections::HashMap;

#[derive(Clone)]
struct AppState {
    pool: PgPool,
    jwt_secret: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct HomeResponse {
    actions_today: Vec<ActionProject>,
    habits_status: Vec<HabitStatus>,
    today: String,
    quote: Option<quote::Quote>,
    config: Config,
    gamification: Gamification,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ObjectiveWithSteps {
    #[serde(flatten)]
    objective: Objective,
    active: bool,
    steps: Vec<Step>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ProjectWithObjectives {
    #[serde(flatten)]
    project: Project,
    objectives: Vec<ObjectiveWithSteps>,
}

#[derive(Serialize)]
struct ProjectsResponse {
    projects: Vec<ProjectWithObjectives>,
}

#[derive(Serialize)]
struct ObjectivesResponse {
    objectives: Vec<ObjectiveWithSteps>,
}

/// Starts the HTTP service on the given port.
pub async fn serve(pool: PgPool, jwt_secret: String, port: u16) -> Result<(), String> {
    let state = AppState { pool, jwt_secret };
    let app = Router::new()
        .route("/api/auth/login", post(login))
        .route("/api/auth/me", get(me))
        .route("/api/home", get(home))
        .route("/api/home/complete-step", post(complete_step))
        .route("/api/home/finish-project", post(finish_project))
        .route("/api/home/toggle-habit", post(toggle_habit))
        .route("/api/steps/add", post(add_step))
        .route("/api/steps/bulk", post(bulk_steps))
        .route("/api/steps/reorder", post(reorder_steps))
        .route("/api/steps/{id}/edit", post(edit_step))
        .route("/api/steps/{id}/toggle", post(toggle_step))
        .route("/api/steps/{id}/delete", post(delete_step))
        .route("/api/steps/{id}/move", post(move_step))
        .route("/api/habits", get(habits))
        .route("/api/habits/add", post(add_habit))
        .route("/api/habits/{id}/edit", post(edit_habit))
        .route("/api/habits/{id}/delete", post(delete_habit))
        .route("/api/projects", get(projects))
        .route("/api/projects/add", post(add_project))
        .route("/api/projects/reorder", post(reorder_projects))
        .route("/api/projects/{id}/edit", post(edit_project))
        .route("/api/objectives", get(objectives))
        .route("/api/objectives/add", post(add_objective))
        .route("/api/objectives/reorder", post(reorder_objectives))
        .route("/api/objectives/{id}/edit", post(edit_objective))
        .route("/api/objectives/{id}/finish", post(finish_objective))
        .route("/api/objectives/{id}/delete", post(delete_objective))
        .route("/api/settings", get(settings).post(save_settings))
        .fallback(fallback)
        .layer(middleware::from_fn_with_state(
            state.clone(),
            auth_middleware,
        ))
        .with_state(state);
    let listener = tokio::net::TcpListener::bind(("0.0.0.0", port))
        .await
        .map_err(|error| error.to_string())?;
    println!("Vector in ascolto su http://localhost:{port}");
    axum::serve(listener, app)
        .await
        .map_err(|error| error.to_string())
}

fn json_response(status: StatusCode, value: &Value) -> Response {
    let body = serde_json::to_vec(value).unwrap_or_else(|_| b"{}".to_vec());
    Response::builder()
        .status(status)
        .header(header::CONTENT_TYPE, "application/json; charset=utf-8")
        .body(Body::from(body))
        .unwrap_or_else(|_| Response::new(Body::empty()))
}

fn serialize_response<T: Serialize>(status: StatusCode, value: &T) -> Response {
    match serde_json::to_value(value) {
        Ok(json) => json_response(status, &json),
        Err(error) => message_error(StatusCode::INTERNAL_SERVER_ERROR, &error.to_string()),
    }
}

fn message_error(status: StatusCode, message: &str) -> Response {
    json_response(status, &json!({"ok": false, "error": message}))
}

fn db_error(error: sqlx::Error) -> Response {
    message_error(StatusCode::INTERNAL_SERVER_ERROR, &error.to_string())
}

fn parse_body(bytes: &Bytes) -> Value {
    serde_json::from_slice::<Value>(bytes).unwrap_or_else(|_| json!({}))
}

fn string_field(body: &Value, key: &str) -> Option<String> {
    body.get(key).and_then(Value::as_str).map(str::to_string)
}

fn truthy(value: Option<&Value>) -> bool {
    match value {
        Some(Value::String(text)) => !text.is_empty(),
        Some(Value::Number(number)) => number.as_f64().map(|n| n != 0.0).unwrap_or(false),
        Some(Value::Bool(flag)) => *flag,
        _ => false,
    }
}

fn scalar_to_string(value: &Value) -> Option<String> {
    match value {
        Value::String(text) => Some(text.clone()),
        Value::Number(number) => Some(number.to_string()),
        Value::Bool(flag) => Some(flag.to_string()),
        _ => None,
    }
}

async fn auth_middleware(State(state): State<AppState>, mut req: Request, next: Next) -> Response {
    let path = req.uri().path().to_string();
    let method = req.method().clone();
    if method == Method::POST && path.trim_end_matches('/') == "/api/auth/login" {
        return next.run(req).await;
    }
    if path == "/api" || path.starts_with("/api/") {
        let header_value = req
            .headers()
            .get(header::AUTHORIZATION)
            .and_then(|value| value.to_str().ok())
            .unwrap_or("");
        let mut parts = header_value.split(' ');
        let scheme = parts.next().unwrap_or("");
        let token = parts.next().unwrap_or("");
        if scheme != "Bearer" || token.is_empty() {
            return message_error(StatusCode::UNAUTHORIZED, "Autenticazione richiesta.");
        }
        match auth::verify_token(token, &state.jwt_secret) {
            Ok(claims) => {
                req.extensions_mut().insert(claims);
                next.run(req).await
            }
            Err(_) => message_error(StatusCode::UNAUTHORIZED, "Sessione scaduta o non valida."),
        }
    } else {
        next.run(req).await
    }
}

async fn login(State(state): State<AppState>, body: Bytes) -> Response {
    let body = parse_body(&body);
    let email_value = body.get("email");
    let password_value = body.get("password");
    if !truthy(email_value) || !truthy(password_value) {
        return message_error(
            StatusCode::BAD_REQUEST,
            "Email e password sono obbligatorie.",
        );
    }
    let email = email_value
        .and_then(scalar_to_string)
        .unwrap_or_default()
        .trim()
        .to_string();
    let password = password_value
        .and_then(scalar_to_string)
        .unwrap_or_default();
    let user = match db::find_user_by_email(&state.pool, &email).await {
        Ok(Some(user)) => user,
        Ok(None) => return message_error(StatusCode::UNAUTHORIZED, "Credenziali non valide."),
        Err(error) => return db_error(error),
    };
    if !auth::check_password(&password, &user.password_hash) {
        return message_error(StatusCode::UNAUTHORIZED, "Credenziali non valide.");
    }
    match auth::sign_token(&user.id, &user.email, &state.jwt_secret) {
        Ok(token) => json_response(
            StatusCode::OK,
            &json!({"ok": true, "token": token, "email": user.email}),
        ),
        Err(error) => message_error(StatusCode::INTERNAL_SERVER_ERROR, &error),
    }
}

async fn me(Extension(claims): Extension<Claims>) -> Response {
    json_response(StatusCode::OK, &json!({"ok": true, "email": claims.email}))
}

async fn home(State(state): State<AppState>) -> Response {
    let quote = quote::fetch_random_quote().await;
    let today = domain::today_str();
    let (config, log, steps, objectives) = match tokio::try_join!(
        db::read_config(&state.pool),
        db::read_log(&state.pool),
        db::read_steps(&state.pool),
        db::read_objectives(&state.pool)
    ) {
        Ok(values) => values,
        Err(error) => return db_error(error),
    };
    let (actions_today, habits_status) =
        domain::build_home_data(&config, &log, &steps, &objectives, &today);
    let gamification = domain::build_gamification(&config, &log, &steps, &objectives, &today);
    serialize_response(
        StatusCode::OK,
        &HomeResponse {
            actions_today,
            habits_status,
            today,
            quote,
            config,
            gamification,
        },
    )
}

async fn complete_step(State(state): State<AppState>, body: Bytes) -> Response {
    let body = parse_body(&body);
    let project_id = string_field(&body, "projectId");
    let step_id = string_field(&body, "stepId");
    let (config, log, mut steps, objectives) = match tokio::try_join!(
        db::read_config(&state.pool),
        db::read_log(&state.pool),
        db::read_steps(&state.pool),
        db::read_objectives(&state.pool)
    ) {
        Ok(values) => values,
        Err(error) => return db_error(error),
    };
    let today = domain::today_str();
    let step_index = steps.iter().position(|step| {
        Some(step.id.as_str()) == step_id.as_deref()
            && Some(step.project_id.as_str()) == project_id.as_deref()
            && !step.done
    });
    let Some(step_index) = step_index else {
        return message_error(StatusCode::NOT_FOUND, "Step non trovato o già completato.");
    };
    let project_id = project_id.unwrap_or_default();
    let step_id = step_id.unwrap_or_default();
    let today_entry = domain::get_entry(&log, &today).cloned();
    let counts_before: HashMap<String, usize> = config
        .projects
        .iter()
        .map(|project| {
            (
                project.id.clone(),
                domain::steps_logged_today(today_entry.as_ref(), &project.id).len(),
            )
        })
        .collect();
    let mut gate_counts = counts_before.clone();
    *gate_counts.entry(project_id.clone()).or_insert(0) += 1;

    let active_objective = domain::active_objectives_by_priority(&objectives, &project_id)
        .into_iter()
        .next();
    let belongs_to_active = active_objective
        .map(|objective| steps[step_index].objective_id.as_deref() == Some(objective.id.as_str()))
        .unwrap_or(false);
    if !belongs_to_active {
        return message_error(
            StatusCode::BAD_REQUEST,
            "Questo task appartiene a un obiettivo non ancora attivo.",
        );
    }

    if config.enforce_priority_order {
        if let Some(violation) =
            domain::check_priority_gate(&config, &gate_counts, &steps, &project_id)
        {
            let error = format!(
                "\"Lo devi fare!!!!\" è attivo: registra prima almeno uno step su \"{}\" (priorità più alta) prima di registrarne su \"{}\".",
                violation.blocking_project, violation.blocked_project
            );
            return message_error(StatusCode::BAD_REQUEST, &error);
        }
    }
    if config.limit_daily_tasks_by_priority {
        if let Some(violation) =
            domain::check_daily_task_limit_gate(&config, &steps, &counts_before, &project_id)
        {
            let error = if violation.limit == 0 {
                "\"Non esagerare!!\" è attivo: questo progetto è oltre i primi 5 per priorità, resta bloccato finché non termini uno dei primi 5.".to_string()
            } else {
                format!(
                    "\"Non esagerare!!\" è attivo: hai già completato {} step oggi su questo progetto ({}ª posizione per priorità), il limite giornaliero.",
                    violation.limit, violation.rank
                )
            };
            return message_error(StatusCode::BAD_REQUEST, &error);
        }
    }

    steps[step_index].done = true;
    steps[step_index].completed_at = Some(domain::now_iso());
    if let Err(error) = db::write_steps(&state.pool, &steps).await {
        return db_error(error);
    }

    let mut entry = today_entry.unwrap_or_else(|| LogEntry {
        date: String::new(),
        projects: HashMap::new(),
        habits: HashMap::new(),
    });
    entry
        .projects
        .entry(project_id.clone())
        .or_insert_with(|| ProjectLog { steps: Vec::new() })
        .steps
        .push(LoggedStep {
            step_id,
            minutes: 0,
        });
    entry.date = today.clone();
    let mut log = log;
    if let Some(index) = log.iter().position(|item| item.date == today) {
        log[index] = entry;
    } else {
        log.push(entry);
    }
    if let Err(error) = db::write_log(&state.pool, &log).await {
        return db_error(error);
    }

    let next_step = steps
        .iter()
        .find(|step| step.project_id == project_id && !step.done);
    json_response(
        StatusCode::OK,
        &json!({
            "ok": true,
            "nextStepId": next_step.map(|step| step.id.clone()),
            "nextStepText": next_step.map(|step| step.text.clone()),
        }),
    )
}

async fn finish_project(State(state): State<AppState>, body: Bytes) -> Response {
    let body = parse_body(&body);
    let project_id = string_field(&body, "projectId");
    let mut config = match db::read_config(&state.pool).await {
        Ok(config) => config,
        Err(error) => return db_error(error),
    };
    let Some(project) = config
        .projects
        .iter_mut()
        .find(|project| Some(project.id.as_str()) == project_id.as_deref())
    else {
        return message_error(StatusCode::NOT_FOUND, "Progetto non trovato.");
    };
    project.archived = Some(true);
    domain::recompute_priorities(&mut config.projects);
    if let Err(error) = db::write_config(&state.pool, &config).await {
        return db_error(error);
    }
    json_response(StatusCode::OK, &json!({"ok": true}))
}

async fn toggle_habit(State(state): State<AppState>, body: Bytes) -> Response {
    let body = parse_body(&body);
    let habit_id = string_field(&body, "habitId");
    let (config, mut log) =
        match tokio::try_join!(db::read_config(&state.pool), db::read_log(&state.pool)) {
            Ok(values) => values,
            Err(error) => return db_error(error),
        };
    let today = domain::today_str();
    let Some(habit_id) = habit_id.filter(|id| config.habits.iter().any(|habit| habit.id == *id))
    else {
        return message_error(StatusCode::NOT_FOUND, "Habit non trovata.");
    };
    let mut entry = domain::get_entry(&log, &today).cloned().unwrap_or_else(|| {
        let mut default_entry = LogEntry::empty(&today);
        default_entry.projects = HashMap::new();
        default_entry
    });
    let done = !entry.habits.get(&habit_id).copied().unwrap_or(false);
    entry.habits.insert(habit_id.clone(), done);
    entry.date = today.clone();
    if let Some(index) = log.iter().position(|item| item.date == today) {
        log[index] = entry;
    } else {
        log.push(entry);
    }
    if let Err(error) = db::write_log(&state.pool, &log).await {
        return db_error(error);
    }
    let streak = domain::habit_streak(&log, &habit_id, &today);
    json_response(
        StatusCode::OK,
        &json!({"ok": true, "done": done, "streak": streak}),
    )
}

async fn add_step(State(state): State<AppState>, body: Bytes) -> Response {
    let body = parse_body(&body);
    let project_id = string_field(&body, "projectId");
    let objective_id = string_field(&body, "objectiveId");
    let Some(objective_id) = objective_id.filter(|value| !value.is_empty()) else {
        return message_error(StatusCode::BAD_REQUEST, "Obiettivo mancante.");
    };
    let mut steps = match db::read_steps(&state.pool).await {
        Ok(steps) => steps,
        Err(error) => return db_error(error),
    };
    let text = string_field(&body, "text");
    if let Some(trimmed) = text
        .as_deref()
        .map(str::trim)
        .filter(|text| !text.is_empty())
    {
        steps.insert(
            0,
            Step {
                id: domain::generate_id(),
                project_id: project_id.unwrap_or_default(),
                objective_id: Some(objective_id.clone()),
                text: trimmed.to_string(),
                done: false,
                completed_at: None,
                created_at: domain::now_iso(),
            },
        );
        if let Err(error) = db::write_steps(&state.pool, &steps).await {
            return db_error(error);
        }
    }
    let filtered: Vec<Step> = steps
        .into_iter()
        .filter(|step| step.objective_id.as_deref() == Some(objective_id.as_str()))
        .collect();
    json_response(StatusCode::OK, &json!({"ok": true, "steps": filtered}))
}

async fn bulk_steps(State(state): State<AppState>, body: Bytes) -> Response {
    let body = parse_body(&body);
    let project_id = string_field(&body, "projectId");
    let objective_id = string_field(&body, "objectiveId");
    let Some(objective_id) = objective_id.filter(|value| !value.is_empty()) else {
        return message_error(StatusCode::BAD_REQUEST, "Obiettivo mancante.");
    };
    let mut steps = match db::read_steps(&state.pool).await {
        Ok(steps) => steps,
        Err(error) => return db_error(error),
    };
    let bulk_text = string_field(&body, "bulkText").unwrap_or_default();
    let new_texts = domain::parse_bulk_steps(&bulk_text);
    if !new_texts.is_empty() {
        let created_at = domain::now_iso();
        let new_steps: Vec<Step> = new_texts
            .into_iter()
            .map(|text| Step {
                id: domain::generate_id(),
                project_id: project_id.clone().unwrap_or_default(),
                objective_id: Some(objective_id.clone()),
                text,
                done: false,
                completed_at: None,
                created_at: created_at.clone(),
            })
            .collect();
        let mut combined = new_steps;
        combined.extend(steps);
        steps = combined;
        if let Err(error) = db::write_steps(&state.pool, &steps).await {
            return db_error(error);
        }
    }
    let filtered: Vec<Step> = steps
        .into_iter()
        .filter(|step| step.objective_id.as_deref() == Some(objective_id.as_str()))
        .collect();
    json_response(StatusCode::OK, &json!({"ok": true, "steps": filtered}))
}

async fn reorder_steps(State(state): State<AppState>, body: Bytes) -> Response {
    let body = parse_body(&body);
    let project_id = string_field(&body, "projectId");
    let order = body.get("order").and_then(Value::as_array);
    let (Some(project_id), Some(order)) = (project_id.filter(|value| !value.is_empty()), order)
    else {
        return json_response(StatusCode::BAD_REQUEST, &json!({"ok": false}));
    };
    let steps = match db::read_steps(&state.pool).await {
        Ok(steps) => steps,
        Err(error) => return db_error(error),
    };
    let project_steps: Vec<Step> = steps
        .iter()
        .filter(|step| step.project_id == project_id)
        .cloned()
        .collect();
    let by_id: HashMap<&str, &Step> = project_steps
        .iter()
        .map(|step| (step.id.as_str(), step))
        .collect();
    let order_ids: Vec<&str> = order.iter().filter_map(Value::as_str).collect();
    let mut reordered: Vec<Step> = order_ids
        .iter()
        .filter_map(|id| by_id.get(id).map(|step| (*step).clone()))
        .collect();
    for step in &project_steps {
        if !order_ids.contains(&step.id.as_str()) {
            reordered.push(step.clone());
        }
    }
    let mut other_steps: Vec<Step> = steps
        .into_iter()
        .filter(|step| step.project_id != project_id)
        .collect();
    other_steps.extend(reordered);
    if let Err(error) = db::write_steps(&state.pool, &other_steps).await {
        return db_error(error);
    }
    json_response(StatusCode::OK, &json!({"ok": true}))
}

async fn edit_step(
    State(state): State<AppState>,
    axum::extract::Path(id): axum::extract::Path<String>,
    body: Bytes,
) -> Response {
    let body = parse_body(&body);
    let text = string_field(&body, "text");
    let Some(trimmed) = text
        .as_deref()
        .map(str::trim)
        .filter(|text| !text.is_empty())
    else {
        return json_response(StatusCode::BAD_REQUEST, &json!({"ok": false}));
    };
    let mut steps = match db::read_steps(&state.pool).await {
        Ok(steps) => steps,
        Err(error) => return db_error(error),
    };
    let mut found: Option<Step> = None;
    if let Some(step) = steps.iter_mut().find(|step| step.id == id) {
        step.text = trimmed.to_string();
        found = Some(step.clone());
        if let Err(error) = db::write_steps(&state.pool, &steps).await {
            return db_error(error);
        }
    }
    let mut object = Map::new();
    object.insert("ok".to_string(), Value::Bool(true));
    if let Some(step) = found {
        object.insert(
            "step".to_string(),
            serde_json::to_value(step).unwrap_or(Value::Null),
        );
    }
    json_response(StatusCode::OK, &Value::Object(object))
}

async fn toggle_step(
    State(state): State<AppState>,
    axum::extract::Path(id): axum::extract::Path<String>,
) -> Response {
    let mut steps = match db::read_steps(&state.pool).await {
        Ok(steps) => steps,
        Err(error) => return db_error(error),
    };
    let mut found: Option<Step> = None;
    if let Some(step) = steps.iter_mut().find(|step| step.id == id) {
        step.done = !step.done;
        step.completed_at = if step.done {
            Some(domain::now_iso())
        } else {
            None
        };
        found = Some(step.clone());
        if let Err(error) = db::write_steps(&state.pool, &steps).await {
            return db_error(error);
        }
    }
    let mut object = Map::new();
    object.insert("ok".to_string(), Value::Bool(true));
    if let Some(step) = found {
        object.insert(
            "step".to_string(),
            serde_json::to_value(step).unwrap_or(Value::Null),
        );
    }
    json_response(StatusCode::OK, &Value::Object(object))
}

async fn delete_step(
    State(state): State<AppState>,
    axum::extract::Path(id): axum::extract::Path<String>,
) -> Response {
    let steps = match db::read_steps(&state.pool).await {
        Ok(steps) => steps,
        Err(error) => return db_error(error),
    };
    let remaining: Vec<Step> = steps.into_iter().filter(|step| step.id != id).collect();
    if let Err(error) = db::write_steps(&state.pool, &remaining).await {
        return db_error(error);
    }
    json_response(StatusCode::OK, &json!({"ok": true}))
}

async fn move_step(
    State(state): State<AppState>,
    axum::extract::Path(id): axum::extract::Path<String>,
    body: Bytes,
) -> Response {
    let body = parse_body(&body);
    let objective_id = string_field(&body, "objectiveId");
    let Some(objective_id) = objective_id.filter(|value| !value.is_empty()) else {
        return message_error(StatusCode::BAD_REQUEST, "Obiettivo mancante.");
    };
    let (mut steps, objectives) = match tokio::try_join!(
        db::read_steps(&state.pool),
        db::read_objectives(&state.pool)
    ) {
        Ok(values) => values,
        Err(error) => return db_error(error),
    };
    let Some(step_index) = steps.iter().position(|step| step.id == id) else {
        return message_error(StatusCode::NOT_FOUND, "Step non trovato.");
    };
    let target = objectives
        .iter()
        .find(|objective| objective.id == objective_id);
    let Some(target) =
        target.filter(|objective| objective.project_id == steps[step_index].project_id)
    else {
        return message_error(
            StatusCode::BAD_REQUEST,
            "Obiettivo non valido per questo progetto.",
        );
    };
    steps[step_index].objective_id = Some(target.id.clone());
    let updated = steps[step_index].clone();
    if let Err(error) = db::write_steps(&state.pool, &steps).await {
        return db_error(error);
    }
    json_response(StatusCode::OK, &json!({"ok": true, "step": updated}))
}

fn parse_js_int(input: &str) -> Option<i64> {
    let trimmed = input.trim_start();
    let mut chars = trimmed.chars().peekable();
    let mut sign = 1i64;
    match chars.peek() {
        Some('+') => {
            chars.next();
        }
        Some('-') => {
            sign = -1;
            chars.next();
        }
        _ => {}
    }
    let mut digits = String::new();
    while let Some(character) = chars.peek() {
        if character.is_ascii_digit() {
            digits.push(*character);
            chars.next();
        } else {
            break;
        }
    }
    if digits.is_empty() {
        None
    } else {
        digits.parse::<i64>().ok().map(|value| sign * value)
    }
}

fn is_month_param(value: &str) -> bool {
    let bytes = value.as_bytes();
    bytes.len() == 7
        && bytes[..4].iter().all(u8::is_ascii_digit)
        && bytes[4] == b'-'
        && bytes[5..].iter().all(u8::is_ascii_digit)
}

fn is_date_param(value: &str) -> bool {
    let bytes = value.as_bytes();
    bytes.len() == 10
        && bytes[..4].iter().all(u8::is_ascii_digit)
        && bytes[4] == b'-'
        && bytes[5..7].iter().all(u8::is_ascii_digit)
        && bytes[7] == b'-'
        && bytes[8..].iter().all(u8::is_ascii_digit)
}

fn add_months(year: i32, month: u32, delta: i32) -> (i32, u32) {
    let zero_based = year * 12 + (month as i32 - 1) + delta;
    (
        zero_based.div_euclid(12),
        (zero_based.rem_euclid(12) + 1) as u32,
    )
}

async fn habits(
    State(state): State<AppState>,
    Query(params): Query<HashMap<String, String>>,
) -> Response {
    let (config, log, objectives) = match tokio::try_join!(
        db::read_config(&state.pool),
        db::read_log(&state.pool),
        db::read_objectives(&state.pool)
    ) {
        Ok(values) => values,
        Err(error) => return db_error(error),
    };
    let done_map = domain::build_habit_done_map(&config, &log, &objectives);
    let habits = domain::all_habits(&config);
    let view = match params.get("view").map(String::as_str) {
        Some("month") => "month",
        Some("week") => "week",
        _ => "year",
    };
    if view == "year" {
        let year = params
            .get("year")
            .and_then(|value| parse_js_int(value))
            .filter(|value| *value != 0)
            .map(|value| value as i32)
            .unwrap_or_else(domain::local_year);
        let (columns, rows) = domain::build_year_view(&habits, &done_map, year);
        json_response(
            StatusCode::OK,
            &json!({
                "view": view,
                "columns": columns,
                "rows": rows,
                "year": year,
                "prevYear": year - 1,
                "nextYear": year + 1,
            }),
        )
    } else if view == "month" {
        let (year, month) = match params.get("month").filter(|value| is_month_param(value)) {
            Some(value) => (
                value[..4].parse::<i32>().unwrap_or(0),
                value[5..].parse::<u32>().unwrap_or(1),
            ),
            None => {
                let now = domain::local_date();
                (now.year(), now.month())
            }
        };
        let normalized = add_months(year, month, 0);
        let view_year = normalized.0;
        let view_month = normalized.1;
        let (columns, rows) = domain::build_month_view(&habits, &done_map, view_year, view_month);
        let prev = add_months(view_year, view_month, -1);
        let next = add_months(view_year, view_month, 1);
        json_response(
            StatusCode::OK,
            &json!({
                "view": view,
                "columns": columns,
                "rows": rows,
                "year": year,
                "month": month,
                "prevMonth": format!("{:04}-{:02}", prev.0, prev.1),
                "nextMonth": format!("{:04}-{:02}", next.0, next.1),
            }),
        )
    } else {
        let ref_date: NaiveDate = params
            .get("week")
            .filter(|value| is_date_param(value))
            .and_then(|value| domain::parse_date(value))
            .unwrap_or_else(domain::local_date);
        let week_start = domain::start_of_week(ref_date);
        let (columns, rows) = domain::build_week_view(&habits, &done_map, week_start);
        let prev_week = domain::ymd(week_start - Duration::days(7));
        let next_week = domain::ymd(week_start + Duration::days(7));
        json_response(
            StatusCode::OK,
            &json!({
                "view": view,
                "columns": columns,
                "rows": rows,
                "prevWeek": prev_week,
                "nextWeek": next_week,
            }),
        )
    }
}

async fn add_habit(State(state): State<AppState>, body: Bytes) -> Response {
    let body = parse_body(&body);
    let Some(name) = string_field(&body, "name")
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
    else {
        return message_error(StatusCode::BAD_REQUEST, "Nome abitudine mancante.");
    };
    let mut config = match db::read_config(&state.pool).await {
        Ok(config) => config,
        Err(error) => return db_error(error),
    };
    let habit = Habit {
        id: domain::generate_id(),
        name,
    };
    config.habits.push(habit.clone());
    if let Err(error) = db::write_config(&state.pool, &config).await {
        return db_error(error);
    }
    json_response(StatusCode::OK, &json!({"ok": true, "habit": habit}))
}

async fn edit_habit(
    State(state): State<AppState>,
    axum::extract::Path(id): axum::extract::Path<String>,
    body: Bytes,
) -> Response {
    if domain::is_system_habit(&id) {
        return message_error(StatusCode::BAD_REQUEST, "Abitudine di sistema.");
    }
    let body = parse_body(&body);
    let Some(name) = string_field(&body, "name")
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
    else {
        return message_error(StatusCode::BAD_REQUEST, "Nome abitudine mancante.");
    };
    let mut config = match db::read_config(&state.pool).await {
        Ok(config) => config,
        Err(error) => return db_error(error),
    };
    let Some(habit) = config.habits.iter_mut().find(|habit| habit.id == id) else {
        return message_error(StatusCode::NOT_FOUND, "Habit non trovata.");
    };
    habit.name = name;
    let updated = habit.clone();
    if let Err(error) = db::write_config(&state.pool, &config).await {
        return db_error(error);
    }
    json_response(StatusCode::OK, &json!({"ok": true, "habit": updated}))
}

async fn delete_habit(
    State(state): State<AppState>,
    axum::extract::Path(id): axum::extract::Path<String>,
) -> Response {
    if domain::is_system_habit(&id) {
        return message_error(StatusCode::BAD_REQUEST, "Abitudine di sistema.");
    }
    let mut config = match db::read_config(&state.pool).await {
        Ok(config) => config,
        Err(error) => return db_error(error),
    };
    let before = config.habits.len();
    config.habits.retain(|habit| habit.id != id);
    if config.habits.len() == before {
        return message_error(StatusCode::NOT_FOUND, "Habit non trovata.");
    }
    if let Err(error) = db::write_config(&state.pool, &config).await {
        return db_error(error);
    }
    json_response(StatusCode::OK, &json!({"ok": true}))
}

fn objective_with_steps(
    objective: &Objective,
    active_id: Option<&str>,
    steps: &[Step],
) -> ObjectiveWithSteps {
    let mut objective_steps: Vec<Step> = steps
        .iter()
        .filter(|step| step.objective_id.as_deref() == Some(objective.id.as_str()))
        .cloned()
        .collect();
    objective_steps.sort_by_key(|step| step.done);
    ObjectiveWithSteps {
        objective: objective.clone(),
        active: !objective.completed && active_id == Some(objective.id.as_str()),
        steps: objective_steps,
    }
}

async fn projects(State(state): State<AppState>) -> Response {
    let (config, steps, objectives) = match tokio::try_join!(
        db::read_config(&state.pool),
        db::read_steps(&state.pool),
        db::read_objectives(&state.pool)
    ) {
        Ok(values) => values,
        Err(error) => return db_error(error),
    };
    let mut projects: Vec<Project> = config.projects.clone();
    projects.sort_by_key(|project| project.priority);
    let list = projects
        .iter()
        .map(|project| {
            let active = domain::active_objectives_by_priority(&objectives, &project.id)
                .into_iter()
                .next();
            let mut project_objectives: Vec<&Objective> = objectives
                .iter()
                .filter(|objective| objective.project_id == project.id)
                .collect();
            project_objectives.sort_by_key(|objective| objective.priority);
            ProjectWithObjectives {
                project: project.clone(),
                objectives: project_objectives
                    .into_iter()
                    .map(|objective| {
                        objective_with_steps(objective, active.map(|item| item.id.as_str()), &steps)
                    })
                    .collect(),
            }
        })
        .collect();
    serialize_response(StatusCode::OK, &ProjectsResponse { projects: list })
}

fn parse_dollar_value(value: Option<&Value>) -> Option<f64> {
    let raw = match value {
        Some(Value::Number(number)) => number.as_f64()?,
        Some(Value::String(text)) => {
            let trimmed = text.trim().replace(['$', ' '], "");
            if trimmed.is_empty() {
                return None;
            }
            let cleaned = if trimmed.contains(',') && !trimmed.contains('.') {
                trimmed.replace(',', ".")
            } else {
                trimmed.replace(',', "")
            };
            cleaned.parse::<f64>().ok()?
        }
        _ => return None,
    };
    if raw.is_finite() && raw > 0.0 {
        Some((raw * 100.0).round() / 100.0)
    } else {
        None
    }
}

/// Parses an optional effective dollar value. Missing or empty clears it.
fn parse_optional_dollar_value(value: Option<&Value>) -> Result<Option<f64>, ()> {
    match value {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(text)) if text.trim().is_empty() => Ok(None),
        Some(Value::String(text))
            if text
                .trim()
                .chars()
                .all(|ch| ch == '$' || ch.is_whitespace()) =>
        {
            Ok(None)
        }
        other => parse_dollar_value(other).map(Some).ok_or(()),
    }
}

async fn add_project(State(state): State<AppState>, body: Bytes) -> Response {
    let body = parse_body(&body);
    let name = string_field(&body, "name");
    let Some(trimmed) = name
        .as_deref()
        .map(str::trim)
        .filter(|text| !text.is_empty())
    else {
        return message_error(StatusCode::BAD_REQUEST, "Nome progetto mancante.");
    };
    let value_dollars = match parse_optional_dollar_value(body.get("valueDollars")) {
        Ok(value) => value,
        Err(()) => return message_error(StatusCode::BAD_REQUEST, "Valore del progetto mancante."),
    };
    let description = string_field(&body, "description")
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty());
    let mut config = match db::read_config(&state.pool).await {
        Ok(config) => config,
        Err(error) => return db_error(error),
    };
    let max_priority = config
        .projects
        .iter()
        .map(|project| project.priority)
        .max()
        .unwrap_or(0)
        .max(0);
    let project = Project {
        id: domain::generate_id(),
        name: trimmed.to_string(),
        priority: max_priority + 1,
        archived: None,
        description,
        value_dollars,
        value_economic: clamp15(body.get("valueEconomic")),
        value_opportunity: clamp15(body.get("valueOpportunity")),
        value_urgency: clamp15(body.get("valueUrgency")),
        value_effort: clamp15(body.get("valueEffort")),
    };
    let project_id = project.id.clone();
    config.projects.push(project);
    domain::recompute_priorities(&mut config.projects);
    if let Err(error) = db::write_config(&state.pool, &config).await {
        return db_error(error);
    }
    let created = config
        .projects
        .iter()
        .find(|item| item.id == project_id)
        .cloned();
    json_response(StatusCode::OK, &json!({"ok": true, "project": created}))
}

async fn reorder_projects(State(state): State<AppState>, body: Bytes) -> Response {
    let body = parse_body(&body);
    let order = body.get("order").and_then(Value::as_array);
    let Some(order) = order else {
        return message_error(StatusCode::BAD_REQUEST, "Ordine non valido.");
    };
    let mut config = match db::read_config(&state.pool).await {
        Ok(config) => config,
        Err(error) => return db_error(error),
    };
    let by_id: HashMap<String, usize> = config
        .projects
        .iter()
        .enumerate()
        .map(|(index, project)| (project.id.clone(), index))
        .collect();
    for (index, id_value) in order.iter().enumerate() {
        if let Some(id) = id_value.as_str() {
            if let Some(project_index) = by_id.get(id) {
                config.projects[*project_index].priority = index as i32 + 1;
            }
        }
    }
    domain::recompute_priorities(&mut config.projects);
    if let Err(error) = db::write_config(&state.pool, &config).await {
        return db_error(error);
    }
    json_response(StatusCode::OK, &json!({"ok": true, "config": config}))
}

fn clamp15(value: Option<&Value>) -> Option<i32> {
    let raw = match value {
        None | Some(Value::Null) => return None,
        Some(Value::String(text)) if text.is_empty() => return None,
        Some(Value::String(text)) => {
            let trimmed = text.trim();
            if trimmed.is_empty() {
                0.0
            } else {
                trimmed.parse::<f64>().ok()?
            }
        }
        Some(Value::Number(number)) => number.as_f64()?,
        Some(Value::Bool(flag)) => {
            if *flag {
                1.0
            } else {
                0.0
            }
        }
        Some(_) => return None,
    };
    if !raw.is_finite() {
        return None;
    }
    let rounded = raw.round();
    let clamped = rounded.clamp(1.0, 5.0);
    Some(clamped as i32)
}

async fn edit_project(
    State(state): State<AppState>,
    axum::extract::Path(id): axum::extract::Path<String>,
    body: Bytes,
) -> Response {
    let body = parse_body(&body);
    let name = string_field(&body, "name");
    let description = string_field(&body, "description");
    let mut config = match db::read_config(&state.pool).await {
        Ok(config) => config,
        Err(error) => return db_error(error),
    };
    let Some(project) = config.projects.iter_mut().find(|project| project.id == id) else {
        return message_error(StatusCode::NOT_FOUND, "Progetto non trovato.");
    };
    let Some(trimmed_name) = name
        .as_deref()
        .map(str::trim)
        .filter(|text| !text.is_empty())
    else {
        return message_error(StatusCode::BAD_REQUEST, "Nome progetto mancante.");
    };
    project.name = trimmed_name.to_string();
    let trimmed_description = description.unwrap_or_default().trim().to_string();
    project.description = if trimmed_description.is_empty() {
        None
    } else {
        Some(trimmed_description)
    };
    if body.get("valueDollars").is_some() {
        match parse_optional_dollar_value(body.get("valueDollars")) {
            Ok(value_dollars) => project.value_dollars = value_dollars,
            Err(()) => {
                return message_error(StatusCode::BAD_REQUEST, "Valore del progetto mancante.")
            }
        }
    }
    project.value_economic = clamp15(body.get("valueEconomic"));
    project.value_opportunity = clamp15(body.get("valueOpportunity"));
    project.value_urgency = clamp15(body.get("valueUrgency"));
    project.value_effort = clamp15(body.get("valueEffort"));
    domain::recompute_priorities(&mut config.projects);
    let updated = config.projects.iter().find(|item| item.id == id).cloned();
    if let Err(error) = db::write_config(&state.pool, &config).await {
        return db_error(error);
    }
    json_response(StatusCode::OK, &json!({"ok": true, "project": updated}))
}

async fn objectives(
    State(state): State<AppState>,
    Query(params): Query<HashMap<String, String>>,
) -> Response {
    let project_id = params.get("projectId").cloned();
    let (objectives, steps) = match tokio::try_join!(
        db::read_objectives(&state.pool),
        db::read_steps(&state.pool)
    ) {
        Ok(values) => values,
        Err(error) => return db_error(error),
    };
    let active = project_id.as_deref().and_then(|id| {
        domain::active_objectives_by_priority(&objectives, id)
            .into_iter()
            .next()
    });
    let active_id = active.map(|objective| objective.id.clone());
    let mut list: Vec<&Objective> = match project_id.as_deref() {
        Some(id) => objectives
            .iter()
            .filter(|objective| objective.project_id == id)
            .collect(),
        None => Vec::new(),
    };
    list.sort_by_key(|objective| objective.priority);
    let mapped = list
        .into_iter()
        .map(|objective| objective_with_steps(objective, active_id.as_deref(), &steps))
        .collect();
    serialize_response(StatusCode::OK, &ObjectivesResponse { objectives: mapped })
}

async fn add_objective(State(state): State<AppState>, body: Bytes) -> Response {
    let body = parse_body(&body);
    let project_id = string_field(&body, "projectId");
    let goal = string_field(&body, "goal");
    let outcome = string_field(&body, "outcome");
    let Some(project_id) = project_id.filter(|value| !value.is_empty()) else {
        return message_error(StatusCode::BAD_REQUEST, "Obiettivo mancante.");
    };
    let Some(trimmed_goal) = goal
        .as_deref()
        .map(str::trim)
        .filter(|text| !text.is_empty())
    else {
        return message_error(StatusCode::BAD_REQUEST, "Obiettivo mancante.");
    };
    let mut objectives = match db::read_objectives(&state.pool).await {
        Ok(objectives) => objectives,
        Err(error) => return db_error(error),
    };
    let max_priority = objectives
        .iter()
        .filter(|objective| objective.project_id == project_id)
        .map(|objective| objective.priority)
        .max()
        .unwrap_or(0)
        .max(0);
    let objective = Objective {
        id: domain::generate_id(),
        project_id,
        goal: trimmed_goal.to_string(),
        outcome: outcome.unwrap_or_default().trim().to_string(),
        priority: max_priority + 1,
        completed: false,
        completed_at: None,
        created_at: domain::now_iso(),
    };
    objectives.push(objective.clone());
    if let Err(error) = db::write_objectives(&state.pool, &objectives).await {
        return db_error(error);
    }
    json_response(StatusCode::OK, &json!({"ok": true, "objective": objective}))
}

async fn reorder_objectives(State(state): State<AppState>, body: Bytes) -> Response {
    let body = parse_body(&body);
    let project_id = string_field(&body, "projectId");
    let order = body.get("order").and_then(Value::as_array);
    let (Some(project_id), Some(order)) = (project_id.filter(|value| !value.is_empty()), order)
    else {
        return message_error(StatusCode::BAD_REQUEST, "Ordine non valido.");
    };
    let mut objectives = match db::read_objectives(&state.pool).await {
        Ok(objectives) => objectives,
        Err(error) => return db_error(error),
    };
    let by_id: HashMap<String, usize> = objectives
        .iter()
        .enumerate()
        .filter(|(_, objective)| objective.project_id == project_id)
        .map(|(index, objective)| (objective.id.clone(), index))
        .collect();
    for (index, id_value) in order.iter().enumerate() {
        if let Some(id) = id_value.as_str() {
            if let Some(objective_index) = by_id.get(id) {
                objectives[*objective_index].priority = index as i32 + 1;
            }
        }
    }
    if let Err(error) = db::write_objectives(&state.pool, &objectives).await {
        return db_error(error);
    }
    json_response(StatusCode::OK, &json!({"ok": true}))
}

async fn edit_objective(
    State(state): State<AppState>,
    axum::extract::Path(id): axum::extract::Path<String>,
    body: Bytes,
) -> Response {
    let body = parse_body(&body);
    let goal = string_field(&body, "goal");
    let outcome = string_field(&body, "outcome");
    let Some(trimmed_goal) = goal
        .as_deref()
        .map(str::trim)
        .filter(|text| !text.is_empty())
    else {
        return message_error(StatusCode::BAD_REQUEST, "Obiettivo mancante.");
    };
    let mut objectives = match db::read_objectives(&state.pool).await {
        Ok(objectives) => objectives,
        Err(error) => return db_error(error),
    };
    let Some(objective) = objectives.iter_mut().find(|objective| objective.id == id) else {
        return message_error(StatusCode::NOT_FOUND, "Obiettivo non trovato.");
    };
    objective.goal = trimmed_goal.to_string();
    objective.outcome = outcome.unwrap_or_default().trim().to_string();
    let updated = objective.clone();
    if let Err(error) = db::write_objectives(&state.pool, &objectives).await {
        return db_error(error);
    }
    json_response(StatusCode::OK, &json!({"ok": true, "objective": updated}))
}

async fn finish_objective(
    State(state): State<AppState>,
    axum::extract::Path(id): axum::extract::Path<String>,
) -> Response {
    let (mut objectives, steps) = match tokio::try_join!(
        db::read_objectives(&state.pool),
        db::read_steps(&state.pool)
    ) {
        Ok(values) => values,
        Err(error) => return db_error(error),
    };
    let Some(objective) = objectives.iter_mut().find(|objective| objective.id == id) else {
        return message_error(StatusCode::NOT_FOUND, "Obiettivo non trovato.");
    };
    let has_open_step = steps
        .iter()
        .any(|step| step.objective_id == Some(objective.id.clone()) && !step.done);
    if has_open_step {
        return message_error(
            StatusCode::BAD_REQUEST,
            "L'obiettivo ha ancora task aperti.",
        );
    }
    objective.completed = true;
    objective.completed_at = Some(domain::now_iso());
    if let Err(error) = db::write_objectives(&state.pool, &objectives).await {
        return db_error(error);
    }
    json_response(StatusCode::OK, &json!({"ok": true}))
}

async fn delete_objective(
    State(state): State<AppState>,
    axum::extract::Path(id): axum::extract::Path<String>,
) -> Response {
    let (objectives, steps) = match tokio::try_join!(
        db::read_objectives(&state.pool),
        db::read_steps(&state.pool)
    ) {
        Ok(values) => values,
        Err(error) => return db_error(error),
    };
    let Some(objective) = objectives.iter().find(|objective| objective.id == id) else {
        return message_error(StatusCode::NOT_FOUND, "Obiettivo non trovato.");
    };
    let has_steps = steps
        .iter()
        .any(|step| step.objective_id == Some(objective.id.clone()));
    if has_steps {
        return message_error(
            StatusCode::BAD_REQUEST,
            "Sposta o cancella prima i task di questo obiettivo.",
        );
    }
    let remaining: Vec<Objective> = objectives
        .into_iter()
        .filter(|objective| objective.id != id)
        .collect();
    if let Err(error) = db::write_objectives(&state.pool, &remaining).await {
        return db_error(error);
    }
    json_response(StatusCode::OK, &json!({"ok": true}))
}

async fn settings(State(state): State<AppState>) -> Response {
    match db::read_config(&state.pool).await {
        Ok(config) => json_response(StatusCode::OK, &json!({"config": config})),
        Err(error) => db_error(error),
    }
}

async fn save_settings(State(state): State<AppState>, body: Bytes) -> Response {
    let body = parse_body(&body);
    let mut config = match db::read_config(&state.pool).await {
        Ok(config) => config,
        Err(error) => return db_error(error),
    };
    if let Some(object) = body.as_object() {
        if object.contains_key("enforcePriorityOrder") {
            config.enforce_priority_order =
                body.get("enforcePriorityOrder") == Some(&Value::Bool(true));
        }
        if object.contains_key("limitDailyTasksByPriority") {
            config.limit_daily_tasks_by_priority =
                body.get("limitDailyTasksByPriority") == Some(&Value::Bool(true));
        }
    }
    if let Err(error) = db::write_config(&state.pool, &config).await {
        return db_error(error);
    }
    json_response(StatusCode::OK, &json!({"ok": true, "config": config}))
}

async fn fallback(State(_state): State<AppState>, req: Request) -> Response {
    let method = req.method().clone();
    let path = req.uri().path().to_string();
    if path.starts_with("/api/") {
        let text = format!("Cannot {} {path}", method.as_str());
        let body = format!(
            "<!DOCTYPE html>\n<html lang=\"en\">\n<head>\n<meta charset=\"utf-8\">\n<title>Error</title>\n</head>\n<body>\n<pre>{text}</pre>\n</body>\n</html>\n"
        );
        return Response::builder()
            .status(StatusCode::NOT_FOUND)
            .header(header::CONTENT_TYPE, "text/html; charset=utf-8")
            .body(Body::from(body))
            .unwrap_or_else(|_| Response::new(Body::empty()));
    }
    if method != Method::GET && method != Method::HEAD {
        return Response::builder()
            .status(StatusCode::NOT_FOUND)
            .header(header::CONTENT_TYPE, "text/html; charset=utf-8")
            .body(Body::from(format!(
                "<!DOCTYPE html>\n<html lang=\"en\">\n<head>\n<meta charset=\"utf-8\">\n<title>Error</title>\n</head>\n<body>\n<pre>Cannot {} {path}</pre>\n</body>\n</html>\n",
                method.as_str()
            )))
            .unwrap_or_else(|_| Response::new(Body::empty()));
    }
    let (content, content_type) = frontend::resolve(&path);
    let mut builder = Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, content_type)
        .header(header::CONTENT_LENGTH, content.len().to_string());
    if method == Method::HEAD {
        builder = builder.header(header::ACCEPT_RANGES, "bytes");
    }
    builder
        .body(if method == Method::HEAD {
            Body::empty()
        } else {
            Body::from(content.to_vec())
        })
        .unwrap_or_else(|_| Response::new(Body::empty()))
}
