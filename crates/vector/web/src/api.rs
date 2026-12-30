//! HTTP client and DTOs for the Vector API.

use gloo_net::http::Request;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

pub const TOKEN_KEY: &str = "vector.token";
pub const EMAIL_KEY: &str = "vector.email";

#[derive(Clone, Debug)]
pub struct ApiError {
    pub message: String,
    pub status: u16,
}

impl ApiError {
    fn network(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            status: 0,
        }
    }
}

#[derive(Deserialize)]
struct ErrorBody {
    error: Option<String>,
}

fn stored(key: &str) -> String {
    web_sys::window()
        .and_then(|window| window.local_storage().ok().flatten())
        .and_then(|storage| storage.get_item(key).ok().flatten())
        .unwrap_or_default()
}

pub fn get_token() -> String {
    stored(TOKEN_KEY)
}

pub fn get_email() -> String {
    stored(EMAIL_KEY)
}

pub fn save_session(token: &str, email: &str) {
    if let Some(storage) =
        web_sys::window().and_then(|window| window.local_storage().ok().flatten())
    {
        let _ = storage.set_item(TOKEN_KEY, token);
        let _ = storage.set_item(EMAIL_KEY, email);
    }
}

pub fn clear_session() {
    if let Some(storage) =
        web_sys::window().and_then(|window| window.local_storage().ok().flatten())
    {
        let _ = storage.remove_item(TOKEN_KEY);
        let _ = storage.remove_item(EMAIL_KEY);
    }
}

async fn decode<T: DeserializeOwned>(
    response: gloo_net::http::Response,
    auth: bool,
) -> Result<T, ApiError> {
    let status = response.status();
    if !(200..300).contains(&status) || status == 0 {
        let message = response
            .json::<ErrorBody>()
            .await
            .ok()
            .and_then(|body| body.error)
            .filter(|text| !text.is_empty());
        let message = match message {
            Some(text) => text,
            None if status == 0 && auth => {
                "Impossibile raggiungere il server. Controlla la connessione.".to_string()
            }
            None if status == 0 => "Credenziali non valide.".to_string(),
            None => format!("Richiesta non riuscita ({status})."),
        };
        return Err(ApiError { message, status });
    }
    response
        .json::<T>()
        .await
        .map_err(|error| ApiError::network(format!("Risposta non valida dal server: {error}")))
}

pub async fn get<T: DeserializeOwned>(path: &str) -> Result<T, ApiError> {
    let token = get_token();
    let mut request = Request::get(path);
    if !token.is_empty() {
        request = request.header("Authorization", &format!("Bearer {token}"));
    }
    let response = request.send().await.map_err(|error| {
        ApiError::network(format!("Impossibile raggiungere il server: {error}"))
    })?;
    decode(response, true).await
}

pub async fn post<T: DeserializeOwned>(path: &str, body: Value) -> Result<T, ApiError> {
    let token = get_token();
    let mut request = Request::post(path).header("Content-Type", "application/json");
    if !token.is_empty() {
        request = request.header("Authorization", &format!("Bearer {token}"));
    }
    let request = request
        .json(&body)
        .map_err(|error| ApiError::network(error.to_string()))?;
    let response = request.send().await.map_err(|error| {
        ApiError::network(format!("Impossibile raggiungere il server: {error}"))
    })?;
    decode(response, true).await
}

/* ------------------------------------------------------------------ */
/* DTOs                                                                */
/* ------------------------------------------------------------------ */

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Project {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub priority: i32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub archived: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value_dollars: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value_economic: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value_opportunity: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value_urgency: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value_effort: Option<i32>,
}

impl Project {
    pub fn is_archived(&self) -> bool {
        self.archived == Some(true)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Step {
    pub id: String,
    #[serde(default)]
    pub project_id: String,
    #[serde(default)]
    pub objective_id: Option<String>,
    pub text: String,
    #[serde(default)]
    pub done: bool,
    #[serde(default)]
    pub completed_at: Option<String>,
    #[serde(default)]
    pub created_at: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Objective {
    pub id: String,
    #[serde(default)]
    pub project_id: String,
    pub goal: String,
    #[serde(default)]
    pub outcome: String,
    #[serde(default)]
    pub priority: i32,
    #[serde(default)]
    pub completed: bool,
    #[serde(default)]
    pub completed_at: Option<String>,
    #[serde(default)]
    pub created_at: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ObjectiveWithSteps {
    #[serde(flatten)]
    pub objective: Objective,
    #[serde(default)]
    pub active: bool,
    #[serde(default)]
    pub steps: Vec<Step>,
}

impl ObjectiveWithSteps {
    pub fn open_steps(&self) -> usize {
        self.steps.iter().filter(|step| !step.done).count()
    }

    pub fn done_steps(&self) -> usize {
        self.steps.iter().filter(|step| step.done).count()
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectWithObjectives {
    #[serde(flatten)]
    pub project: Project,
    #[serde(default)]
    pub objectives: Vec<ObjectiveWithSteps>,
}

#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActionProject {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub priority: i32,
    #[serde(default)]
    pub archived: Option<bool>,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub value_dollars: Option<f64>,
    #[serde(default)]
    pub value_economic: Option<i32>,
    #[serde(default)]
    pub value_opportunity: Option<i32>,
    #[serde(default)]
    pub value_urgency: Option<i32>,
    #[serde(default)]
    pub value_effort: Option<i32>,
    #[serde(default)]
    pub done_today: bool,
    #[serde(default)]
    pub days_since: Option<i64>,
    #[serde(default)]
    pub urgent: bool,
    #[serde(default)]
    pub workable: bool,
    #[serde(default)]
    pub has_backlog: bool,
    #[serde(default)]
    pub next_step_id: Option<String>,
    #[serde(default)]
    pub next_step_text: Option<String>,
    #[serde(default)]
    pub active_objective_id: Option<String>,
    #[serde(default)]
    pub active_objective_goal: Option<String>,
    #[serde(default)]
    pub active_objective_outcome: Option<String>,
    #[serde(default)]
    pub objective_complete: bool,
    #[serde(default)]
    pub all_objectives_done: bool,
    #[serde(default)]
    pub active_objective_empty: bool,
    #[serde(default)]
    pub priority_rank: Option<usize>,
    #[serde(default)]
    pub daily_task_limit: i64,
    #[serde(default)]
    pub completed_today_count: usize,
    /// Not part of the API payload; filled client-side from project data when available.
    #[serde(default)]
    pub objectives_count: usize,
}

impl ActionProject {
    pub fn value(&self) -> f64 {
        self.value_dollars
            .filter(|value| value.is_finite() && *value > 0.0)
            .unwrap_or(0.0)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Habit {
    pub id: String,
    pub name: String,
}

pub const SYSTEM_HABIT_WORK: &str = "__work_on_projects__";
pub const SYSTEM_HABIT_GOALS: &str = "__set_goals__";

pub fn is_system_habit(id: &str) -> bool {
    id == SYSTEM_HABIT_WORK || id == SYSTEM_HABIT_GOALS
}

pub fn system_habit_subtitle(id: &str) -> &'static str {
    if id == SYSTEM_HABIT_WORK {
        "Si completa quando registri uno step su un progetto"
    } else {
        "Si completa quando definisci un nuovo obiettivo"
    }
}

#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HabitStatus {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub done_today: bool,
    #[serde(default)]
    pub streak: i64,
}

#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Quote {
    #[serde(default)]
    pub text: String,
    #[serde(default)]
    pub author: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Gamification {
    #[serde(default)]
    pub xp: i64,
    #[serde(default)]
    pub level: i64,
    #[serde(default)]
    pub level_title: String,
    #[serde(default)]
    pub level_progress: i64,
    #[serde(default)]
    pub level_span: i64,
    #[serde(default)]
    pub level_start: i64,
    #[serde(default)]
    pub next_level_xp: i64,
    #[serde(default)]
    pub today_xp: i64,
    #[serde(default)]
    pub daily_xp_goal: i64,
    #[serde(default)]
    pub day_streak: i64,
    #[serde(default)]
    pub steps_done: i64,
    #[serde(default)]
    pub objectives_done: i64,
    #[serde(default)]
    pub projects_done: i64,
    #[serde(default)]
    pub habit_checks: i64,
    #[serde(default)]
    pub value_unlocked: f64,
    #[serde(default)]
    pub value_active: f64,
}

impl Gamification {
    pub fn level_pct(&self) -> f64 {
        if self.level_span <= 0 {
            0.0
        } else {
            ((self.level_progress as f64 / self.level_span as f64) * 100.0).clamp(0.0, 100.0)
        }
    }

    pub fn daily_pct(&self) -> f64 {
        if self.daily_xp_goal <= 0 {
            0.0
        } else {
            ((self.today_xp as f64 / self.daily_xp_goal as f64) * 100.0).clamp(0.0, 100.0)
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Config {
    #[serde(default)]
    pub urgency_threshold_days: i32,
    #[serde(default)]
    pub enforce_priority_order: bool,
    #[serde(default)]
    pub limit_daily_tasks_by_priority: bool,
    #[serde(default)]
    pub projects: Vec<Project>,
    #[serde(default)]
    pub habits: Vec<Habit>,
}

#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HomeData {
    #[serde(default)]
    pub actions_today: Vec<ActionProject>,
    #[serde(default)]
    pub habits_status: Vec<HabitStatus>,
    #[serde(default)]
    pub today: String,
    #[serde(default)]
    pub quote: Option<Quote>,
    #[serde(default)]
    pub config: Config,
    #[serde(default)]
    pub gamification: Gamification,
}

/* ---- Habit heatmaps ---- */

#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
pub struct HeatmapColumn {
    #[serde(default)]
    pub label: String,
}

#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
pub struct HeatmapCell {
    #[serde(default)]
    pub level: i32,
    #[serde(default)]
    pub title: String,
}

#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HeatmapRow {
    #[serde(default)]
    pub habit: Habit,
    #[serde(default)]
    pub cells: Vec<HeatmapCell>,
}

#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HabitsData {
    #[serde(default)]
    pub view: String,
    #[serde(default)]
    pub columns: Vec<HeatmapColumn>,
    #[serde(default)]
    pub rows: Vec<HeatmapRow>,
    #[serde(default)]
    pub year: Option<i32>,
    #[serde(default)]
    pub prev_year: Option<i32>,
    #[serde(default)]
    pub next_year: Option<i32>,
    #[serde(default)]
    pub month: Option<u32>,
    #[serde(default)]
    pub prev_month: Option<String>,
    #[serde(default)]
    pub next_month: Option<String>,
    #[serde(default)]
    pub prev_week: Option<String>,
    #[serde(default)]
    pub next_week: Option<String>,
}

/* ---- Response envelopes ---- */

#[derive(Deserialize)]
struct LoginResponse {
    token: String,
    email: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct CompleteStepResponse {
    #[serde(default)]
    next_step_id: Option<String>,
    #[serde(default)]
    next_step_text: Option<String>,
}

#[derive(Deserialize)]
struct ToggleHabitResponse {
    done: bool,
}

#[derive(Deserialize)]
struct ProjectResponse {
    project: Option<Project>,
}

#[derive(Deserialize)]
struct ProjectsResponse {
    #[serde(default)]
    projects: Vec<ProjectWithObjectives>,
}

#[derive(Deserialize)]
struct StepsResponse {
    #[serde(default)]
    steps: Vec<Step>,
}

#[derive(Deserialize)]
struct SettingsResponse {
    config: Config,
}

#[derive(Deserialize)]
struct OkResponse {}

/* ---- Endpoint helpers ---- */

pub async fn login(email: &str, password: &str) -> Result<(String, String), ApiError> {
    let request = Request::post("/api/auth/login")
        .header("Content-Type", "application/json")
        .json(&json!({ "email": email, "password": password }))
        .map_err(|error| ApiError::network(error.to_string()))?;
    let response = request.send().await.map_err(|error| {
        ApiError::network(format!(
            "Impossibile raggiungere il server. Controlla la connessione. ({error})"
        ))
    })?;
    let data: LoginResponse = decode(response, false).await?;
    Ok((data.token, data.email))
}

pub async fn fetch_home() -> Result<HomeData, ApiError> {
    get("/api/home").await
}

pub async fn complete_step(
    project_id: &str,
    step_id: &str,
) -> Result<(Option<String>, Option<String>), ApiError> {
    let data: CompleteStepResponse = post(
        "/api/home/complete-step",
        json!({ "projectId": project_id, "stepId": step_id }),
    )
    .await?;
    Ok((data.next_step_id, data.next_step_text))
}

pub async fn finish_project(project_id: &str) -> Result<(), ApiError> {
    let _: OkResponse = post(
        "/api/home/finish-project",
        json!({ "projectId": project_id }),
    )
    .await?;
    Ok(())
}

pub async fn toggle_habit(habit_id: &str) -> Result<bool, ApiError> {
    let data: ToggleHabitResponse =
        post("/api/home/toggle-habit", json!({ "habitId": habit_id })).await?;
    Ok(data.done)
}

pub async fn add_step(
    project_id: &str,
    objective_id: &str,
    text: &str,
) -> Result<Vec<Step>, ApiError> {
    let data: StepsResponse = post(
        "/api/steps/add",
        json!({ "projectId": project_id, "objectiveId": objective_id, "text": text }),
    )
    .await?;
    Ok(data.steps)
}

pub async fn bulk_steps(
    project_id: &str,
    objective_id: &str,
    bulk_text: &str,
) -> Result<Vec<Step>, ApiError> {
    let data: StepsResponse = post(
        "/api/steps/bulk",
        json!({ "projectId": project_id, "objectiveId": objective_id, "bulkText": bulk_text }),
    )
    .await?;
    Ok(data.steps)
}

pub async fn edit_step(step_id: &str, text: &str) -> Result<(), ApiError> {
    let _: OkResponse = post(
        &format!("/api/steps/{}/edit", encode(step_id)),
        json!({ "text": text }),
    )
    .await?;
    Ok(())
}

pub async fn toggle_step(step_id: &str) -> Result<(), ApiError> {
    let _: OkResponse = post(&format!("/api/steps/{}/toggle", encode(step_id)), json!({})).await?;
    Ok(())
}

pub async fn delete_step(step_id: &str) -> Result<(), ApiError> {
    let _: OkResponse = post(&format!("/api/steps/{}/delete", encode(step_id)), json!({})).await?;
    Ok(())
}

pub async fn move_step(step_id: &str, objective_id: &str) -> Result<(), ApiError> {
    let _: OkResponse = post(
        &format!("/api/steps/{}/move", encode(step_id)),
        json!({ "objectiveId": objective_id }),
    )
    .await?;
    Ok(())
}

pub async fn fetch_projects() -> Result<Vec<ProjectWithObjectives>, ApiError> {
    let data: ProjectsResponse = get("/api/projects").await?;
    Ok(data.projects)
}

pub async fn add_project(payload: Value) -> Result<Option<Project>, ApiError> {
    let data: ProjectResponse = post("/api/projects/add", payload).await?;
    Ok(data.project)
}

pub async fn edit_project(project_id: &str, payload: Value) -> Result<Option<Project>, ApiError> {
    let data: ProjectResponse = post(
        &format!("/api/projects/{}/edit", encode(project_id)),
        payload,
    )
    .await?;
    Ok(data.project)
}

pub async fn add_objective(
    project_id: &str,
    goal: &str,
    outcome: &str,
) -> Result<Objective, ApiError> {
    #[derive(Deserialize)]
    struct Response {
        objective: Objective,
    }
    let data: Response = post(
        "/api/objectives/add",
        json!({ "projectId": project_id, "goal": goal, "outcome": outcome }),
    )
    .await?;
    Ok(data.objective)
}

pub async fn edit_objective(objective_id: &str, goal: &str, outcome: &str) -> Result<(), ApiError> {
    let _: OkResponse = post(
        &format!("/api/objectives/{}/edit", encode(objective_id)),
        json!({ "goal": goal, "outcome": outcome }),
    )
    .await?;
    Ok(())
}

pub async fn reorder_objectives(project_id: &str, order: Vec<String>) -> Result<(), ApiError> {
    let _: OkResponse = post(
        "/api/objectives/reorder",
        json!({ "projectId": project_id, "order": order }),
    )
    .await?;
    Ok(())
}

pub async fn finish_objective(objective_id: &str) -> Result<(), ApiError> {
    let _: OkResponse = post(
        &format!("/api/objectives/{}/finish", encode(objective_id)),
        json!({}),
    )
    .await?;
    Ok(())
}

pub async fn delete_objective(objective_id: &str) -> Result<(), ApiError> {
    let _: OkResponse = post(
        &format!("/api/objectives/{}/delete", encode(objective_id)),
        json!({}),
    )
    .await?;
    Ok(())
}

pub async fn fetch_habits(
    view: &str,
    year: Option<i32>,
    month: Option<&str>,
    week: Option<&str>,
) -> Result<HabitsData, ApiError> {
    let mut query = vec![format!("view={view}")];
    if let Some(year) = year {
        query.push(format!("year={year}"));
    }
    if let Some(month) = month {
        query.push(format!("month={month}"));
    }
    if let Some(week) = week {
        query.push(format!("week={week}"));
    }
    get(&format!("/api/habits?{}", query.join("&"))).await
}

pub async fn add_habit(name: &str) -> Result<Habit, ApiError> {
    #[derive(Deserialize)]
    struct Response {
        habit: Habit,
    }
    let data: Response = post("/api/habits/add", json!({ "name": name })).await?;
    Ok(data.habit)
}

pub async fn edit_habit(habit_id: &str, name: &str) -> Result<(), ApiError> {
    let _: OkResponse = post(
        &format!("/api/habits/{}/edit", encode(habit_id)),
        json!({ "name": name }),
    )
    .await?;
    Ok(())
}

pub async fn delete_habit(habit_id: &str) -> Result<(), ApiError> {
    let _: OkResponse = post(
        &format!("/api/habits/{}/delete", encode(habit_id)),
        json!({}),
    )
    .await?;
    Ok(())
}

pub async fn fetch_settings() -> Result<Config, ApiError> {
    let data: SettingsResponse = get("/api/settings").await?;
    Ok(data.config)
}

pub async fn save_settings(payload: Value) -> Result<Config, ApiError> {
    let data: SettingsResponse = post("/api/settings", payload).await?;
    Ok(data.config)
}

fn encode(segment: &str) -> String {
    let mut encoded = String::new();
    for byte in segment.as_bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                encoded.push(*byte as char);
            }
            other => encoded.push_str(&format!("%{:02X}", other)),
        }
    }
    encoded
}

/* ------------------------------------------------------------------ */
/* Client-side value engine helpers                                    */
/* ------------------------------------------------------------------ */

pub fn project_value(project: &Project) -> f64 {
    project
        .value_dollars
        .filter(|value| value.is_finite() && *value > 0.0)
        .unwrap_or(0.0)
}

/// WSJF-lite score: `(economico + opportunità + urgenza) / sforzo`.
/// Returns `None` until all four 1-5 parameters are set.
pub fn value_score(
    economic: Option<i32>,
    opportunity: Option<i32>,
    urgency: Option<i32>,
    effort: Option<i32>,
) -> Option<f64> {
    let (Some(economic), Some(opportunity), Some(urgency), Some(effort)) =
        (economic, opportunity, urgency, effort)
    else {
        return None;
    };
    if !(1..=5).contains(&economic)
        || !(1..=5).contains(&opportunity)
        || !(1..=5).contains(&urgency)
        || !(1..=5).contains(&effort)
    {
        return None;
    }
    Some((economic + opportunity + urgency) as f64 / effort as f64)
}

/// Maps the continuous score to 1-5 dollar symbols, replicating the legacy
/// `max(1, round(score))` rating with the `$`–`$$$$$` cap.
pub fn value_score_dollars(score: f64) -> usize {
    (score.round() as i64).clamp(1, 5) as usize
}

pub fn compare_by_value(a: &Project, b: &Project) -> std::cmp::Ordering {
    let value = project_value(b)
        .partial_cmp(&project_value(a))
        .unwrap_or(std::cmp::Ordering::Equal);
    let urgency = b
        .value_urgency
        .unwrap_or(1)
        .cmp(&a.value_urgency.unwrap_or(1));
    let effort = a
        .value_effort
        .unwrap_or(3)
        .cmp(&b.value_effort.unwrap_or(3));
    value
        .then(urgency)
        .then(effort)
        .then_with(|| a.priority.cmp(&b.priority))
}

/// Estimates the rank of a draft project (or an existing one when `replace_id` is set).
pub fn estimate_rank(projects: &[Project], replace_id: Option<&str>, draft: &Project) -> usize {
    let mut active: Vec<Project> = projects
        .iter()
        .filter(|project| !project.is_archived() && Some(project.id.as_str()) != replace_id)
        .cloned()
        .collect();
    let mut candidate = draft.clone();
    candidate.priority = i32::MAX;
    active.push(candidate);
    active.sort_by(compare_by_value);
    active
        .iter()
        .position(|project| project.id == "__draft__")
        .map(|index| index + 1)
        .unwrap_or(active.len())
}

pub fn project_stats(project: &ProjectWithObjectives) -> (usize, usize, usize, usize) {
    let mut total = 0usize;
    let mut done = 0usize;
    for objective in &project.objectives {
        total += objective.steps.len();
        done += objective.done_steps();
    }
    let pct = (done * 100).checked_div(total).unwrap_or(0);
    (total, done, total.saturating_sub(done), pct)
}
