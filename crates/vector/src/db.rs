//! PostgreSQL storage layer. Original component C-002.
//!
//! The original `src/db.js` module mirrors the old JSON files into seven
//! tables. This module keeps the same schema, table names, read shapes, and
//! full-table transactional writes.

use crate::domain::{
    Config, Habit, LogEntry, Objective, Project, ProjectLog, Step, User,
    DEFAULT_URGENCY_THRESHOLD_DAYS,
};
use chrono::{DateTime, NaiveDate, SecondsFormat, Utc};
use serde_json::Value;
use sqlx::postgres::{PgPool, PgPoolOptions};
use sqlx::Row;
use std::collections::HashMap;

const SCHEMA_SQL: &str = r#"
CREATE TABLE IF NOT EXISTS projects (
  id text PRIMARY KEY,
  name text NOT NULL,
  priority integer NOT NULL,
  archived boolean NOT NULL DEFAULT false,
  description text,
  value_dollars double precision,
  value_economic integer,
  value_opportunity integer,
  value_urgency integer,
  value_effort integer
);
CREATE TABLE IF NOT EXISTS objectives (
  id text PRIMARY KEY,
  project_id text NOT NULL REFERENCES projects(id),
  goal text NOT NULL,
  outcome text NOT NULL,
  priority integer NOT NULL,
  completed boolean NOT NULL DEFAULT false,
  completed_at timestamptz,
  created_at timestamptz NOT NULL
);
CREATE TABLE IF NOT EXISTS steps (
  id text PRIMARY KEY,
  project_id text NOT NULL REFERENCES projects(id),
  objective_id text REFERENCES objectives(id),
  text text NOT NULL,
  done boolean NOT NULL DEFAULT false,
  completed_at timestamptz,
  created_at timestamptz NOT NULL,
  position integer
);
CREATE TABLE IF NOT EXISTS habits (
  id text PRIMARY KEY,
  name text NOT NULL
);
CREATE TABLE IF NOT EXISTS log_entries (
  date date PRIMARY KEY,
  projects jsonb NOT NULL DEFAULT '{}',
  habits jsonb NOT NULL DEFAULT '{}'
);
CREATE TABLE IF NOT EXISTS app_config (
  id integer PRIMARY KEY DEFAULT 1,
  urgency_threshold_days integer NOT NULL,
  enforce_priority_order boolean NOT NULL,
  limit_daily_tasks_by_priority boolean NOT NULL,
  CHECK (id = 1)
);
CREATE TABLE IF NOT EXISTS users (
  id text PRIMARY KEY,
  email text NOT NULL UNIQUE,
  password_hash text NOT NULL,
  created_at timestamptz NOT NULL DEFAULT now()
);
"#;

const STEPS_ALTER_SQL: &str = "ALTER TABLE steps ADD COLUMN IF NOT EXISTS position integer;";

const STEPS_BACKFILL_SQL: &str = r#"
UPDATE steps SET position = sub.rn
FROM (SELECT id, row_number() OVER (ORDER BY created_at) AS rn FROM steps) sub
WHERE steps.id = sub.id AND steps.position IS NULL;
"#;

const PROJECTS_VALUE_ALTER_SQL: &str =
    "ALTER TABLE projects ADD COLUMN IF NOT EXISTS value_dollars double precision;";

const PROJECTS_VALUE_BACKFILL_SQL: &str = r#"
UPDATE projects
SET value_dollars = ROUND(
  (COALESCE(value_economic, 0) + COALESCE(value_opportunity, 0) + COALESCE(value_urgency, 0))
  * 100.0 / GREATEST(COALESCE(value_effort, 1), 1)
)
WHERE value_dollars IS NULL
  AND (value_economic IS NOT NULL OR value_opportunity IS NOT NULL OR value_urgency IS NOT NULL);
"#;

/// Removes libpq options that the Rust driver does not implement.
///
/// The original connection string uses `channel_binding=require`. TLS
/// verification remains enabled through `sslmode`.
pub fn sanitize_database_url(database_url: &str) -> String {
    let Some((base, query)) = database_url.split_once('?') else {
        return database_url.to_string();
    };
    let kept: Vec<&str> = query
        .split('&')
        .filter(|pair| !pair.starts_with("channel_binding="))
        .collect();
    if kept.is_empty() {
        base.to_string()
    } else {
        format!("{base}?{}", kept.join("&"))
    }
}

/// Connects to PostgreSQL with the original pool size.
pub async fn connect(database_url: &str) -> Result<PgPool, sqlx::Error> {
    let url = sanitize_database_url(database_url);
    PgPoolOptions::new().max_connections(10).connect(&url).await
}

/// Creates missing tables and columns.
pub async fn init_schema(pool: &PgPool) -> Result<(), sqlx::Error> {
    sqlx::raw_sql(SCHEMA_SQL).execute(pool).await?;
    sqlx::raw_sql(STEPS_ALTER_SQL).execute(pool).await?;
    sqlx::raw_sql(STEPS_BACKFILL_SQL).execute(pool).await?;
    sqlx::raw_sql(PROJECTS_VALUE_ALTER_SQL)
        .execute(pool)
        .await?;
    sqlx::raw_sql(PROJECTS_VALUE_BACKFILL_SQL)
        .execute(pool)
        .await?;
    Ok(())
}

/// Serializes all full-table writers so concurrent requests cannot deadlock.
async fn lock_writes(tx: &mut sqlx::Transaction<'_, sqlx::Postgres>) -> Result<(), sqlx::Error> {
    sqlx::query("SELECT pg_advisory_xact_lock($1)")
        .bind(0x5645_4354_4f52_i64)
        .execute(&mut **tx)
        .await?;
    Ok(())
}

fn iso(value: DateTime<Utc>) -> String {
    value.to_rfc3339_opts(SecondsFormat::Millis, true)
}

fn parse_ts(value: &str) -> Result<DateTime<Utc>, sqlx::Error> {
    DateTime::parse_from_rfc3339(value)
        .map(|parsed| parsed.with_timezone(&Utc))
        .map_err(|error| sqlx::Error::Protocol(format!("invalid timestamp {value}: {error}")))
}

fn parse_ts_opt(value: &Option<String>) -> Result<Option<DateTime<Utc>>, sqlx::Error> {
    match value {
        Some(text) => parse_ts(text).map(Some),
        None => Ok(None),
    }
}

fn parse_date(value: &str) -> Result<NaiveDate, sqlx::Error> {
    NaiveDate::parse_from_str(value, "%Y-%m-%d")
        .map_err(|error| sqlx::Error::Protocol(format!("invalid date {value}: {error}")))
}

/// Finds a user by lowercase email.
pub async fn find_user_by_email(pool: &PgPool, email: &str) -> Result<Option<User>, sqlx::Error> {
    let row = sqlx::query("SELECT id, email, password_hash FROM users WHERE email = $1")
        .bind(email.to_lowercase())
        .fetch_optional(pool)
        .await?;
    Ok(row.map(|row| User {
        id: row.get("id"),
        email: row.get("email"),
        password_hash: row.get("password_hash"),
    }))
}

/// Inserts a user or replaces the password hash of an existing email.
pub async fn create_user(
    pool: &PgPool,
    id: &str,
    email: &str,
    password_hash: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO users (id, email, password_hash) VALUES ($1,$2,$3)
         ON CONFLICT (email) DO UPDATE SET password_hash = EXCLUDED.password_hash",
    )
    .bind(id)
    .bind(email.to_lowercase())
    .bind(password_hash)
    .execute(pool)
    .await?;
    Ok(())
}

fn project_row_to_domain(row: &sqlx::postgres::PgRow) -> Project {
    let archived: bool = row.get("archived");
    Project {
        id: row.get("id"),
        name: row.get("name"),
        priority: row.get("priority"),
        archived: if archived { Some(true) } else { None },
        description: row.get("description"),
        value_dollars: row.get("value_dollars"),
        value_economic: row.get("value_economic"),
        value_opportunity: row.get("value_opportunity"),
        value_urgency: row.get("value_urgency"),
        value_effort: row.get("value_effort"),
    }
}

/// Reads configuration, projects, and habits.
pub async fn read_config(pool: &PgPool) -> Result<Config, sqlx::Error> {
    let settings_future = sqlx::query(
        "SELECT urgency_threshold_days, enforce_priority_order, limit_daily_tasks_by_priority
         FROM app_config WHERE id = 1",
    )
    .fetch_optional(pool);
    let projects_future =
        sqlx::query("SELECT * FROM projects ORDER BY priority ASC").fetch_all(pool);
    let habits_future = sqlx::query("SELECT * FROM habits").fetch_all(pool);
    let (settings, projects, habits) =
        tokio::try_join!(settings_future, projects_future, habits_future)?;

    let (urgency_threshold_days, enforce_priority_order, limit_daily_tasks_by_priority) =
        match settings {
            Some(row) => (
                row.get::<i32, _>("urgency_threshold_days"),
                row.get::<bool, _>("enforce_priority_order"),
                row.get::<bool, _>("limit_daily_tasks_by_priority"),
            ),
            None => (DEFAULT_URGENCY_THRESHOLD_DAYS, true, true),
        };
    Ok(Config {
        urgency_threshold_days,
        enforce_priority_order,
        limit_daily_tasks_by_priority,
        projects: projects.iter().map(project_row_to_domain).collect(),
        habits: habits
            .iter()
            .map(|row| Habit {
                id: row.get("id"),
                name: row.get("name"),
            })
            .collect(),
    })
}

/// Writes configuration, projects, and habits in one transaction.
pub async fn write_config(pool: &PgPool, config: &Config) -> Result<(), sqlx::Error> {
    let mut tx = pool.begin().await?;
    lock_writes(&mut tx).await?;
    sqlx::query(
        "INSERT INTO app_config (id, urgency_threshold_days, enforce_priority_order, limit_daily_tasks_by_priority)
         VALUES (1, $1, $2, $3)
         ON CONFLICT (id) DO UPDATE SET
           urgency_threshold_days = EXCLUDED.urgency_threshold_days,
           enforce_priority_order = EXCLUDED.enforce_priority_order,
           limit_daily_tasks_by_priority = EXCLUDED.limit_daily_tasks_by_priority",
    )
    .bind(config.urgency_threshold_days)
    .bind(config.enforce_priority_order)
    .bind(config.limit_daily_tasks_by_priority)
    .execute(&mut *tx)
    .await?;

    let project_ids: Vec<String> = config
        .projects
        .iter()
        .map(|project| project.id.clone())
        .collect();
    sqlx::query("DELETE FROM steps WHERE project_id != ALL($1::text[])")
        .bind(&project_ids)
        .execute(&mut *tx)
        .await?;
    sqlx::query("DELETE FROM objectives WHERE project_id != ALL($1::text[])")
        .bind(&project_ids)
        .execute(&mut *tx)
        .await?;
    sqlx::query("DELETE FROM projects WHERE id != ALL($1::text[])")
        .bind(&project_ids)
        .execute(&mut *tx)
        .await?;
    for project in &config.projects {
        sqlx::query(
            "INSERT INTO projects (id, name, priority, archived, description, value_dollars, value_economic, value_opportunity, value_urgency, value_effort)
             VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10)
             ON CONFLICT (id) DO UPDATE SET
               name = EXCLUDED.name,
               priority = EXCLUDED.priority,
               archived = EXCLUDED.archived,
               description = EXCLUDED.description,
               value_dollars = EXCLUDED.value_dollars,
               value_economic = EXCLUDED.value_economic,
               value_opportunity = EXCLUDED.value_opportunity,
               value_urgency = EXCLUDED.value_urgency,
               value_effort = EXCLUDED.value_effort",
        )
        .bind(&project.id)
        .bind(&project.name)
        .bind(project.priority)
        .bind(project.archived == Some(true))
        .bind(&project.description)
        .bind(project.value_dollars)
        .bind(project.value_economic)
        .bind(project.value_opportunity)
        .bind(project.value_urgency)
        .bind(project.value_effort)
        .execute(&mut *tx)
        .await?;
    }

    let habit_ids: Vec<String> = config.habits.iter().map(|habit| habit.id.clone()).collect();
    sqlx::query("DELETE FROM habits WHERE id != ALL($1::text[])")
        .bind(&habit_ids)
        .execute(&mut *tx)
        .await?;
    for habit in &config.habits {
        sqlx::query(
            "INSERT INTO habits (id, name) VALUES ($1,$2)
             ON CONFLICT (id) DO UPDATE SET name = EXCLUDED.name",
        )
        .bind(&habit.id)
        .bind(&habit.name)
        .execute(&mut *tx)
        .await?;
    }
    tx.commit().await?;
    Ok(())
}

/// Reads all daily log entries ordered by date.
pub async fn read_log(pool: &PgPool) -> Result<Vec<LogEntry>, sqlx::Error> {
    let rows = sqlx::query(
        "SELECT date::text AS date, projects, habits FROM log_entries ORDER BY date ASC",
    )
    .fetch_all(pool)
    .await?;
    Ok(rows
        .iter()
        .map(|row| {
            let projects: Value = row.get("projects");
            let habits: Value = row.get("habits");
            LogEntry {
                date: row.get("date"),
                projects: serde_json::from_value::<HashMap<String, ProjectLog>>(projects)
                    .unwrap_or_default(),
                habits: serde_json::from_value::<HashMap<String, bool>>(habits).unwrap_or_default(),
            }
        })
        .collect())
}

/// Replaces all daily log entries in one transaction.
pub async fn write_log(pool: &PgPool, log: &[LogEntry]) -> Result<(), sqlx::Error> {
    let mut tx = pool.begin().await?;
    lock_writes(&mut tx).await?;
    sqlx::query("DELETE FROM log_entries")
        .execute(&mut *tx)
        .await?;
    for entry in log {
        let date = parse_date(&entry.date)?;
        let projects = serde_json::to_value(&entry.projects)
            .map_err(|error| sqlx::Error::Protocol(error.to_string()))?;
        let habits = serde_json::to_value(&entry.habits)
            .map_err(|error| sqlx::Error::Protocol(error.to_string()))?;
        sqlx::query("INSERT INTO log_entries (date, projects, habits) VALUES ($1,$2,$3)")
            .bind(date)
            .bind(projects)
            .bind(habits)
            .execute(&mut *tx)
            .await?;
    }
    tx.commit().await?;
    Ok(())
}

/// Reads all steps in the stored order.
pub async fn read_steps(pool: &PgPool) -> Result<Vec<Step>, sqlx::Error> {
    let rows = sqlx::query(
        "SELECT id, project_id, objective_id, text, done, completed_at, created_at
         FROM steps ORDER BY position ASC NULLS LAST, created_at ASC",
    )
    .fetch_all(pool)
    .await?;
    Ok(rows
        .iter()
        .map(|row| {
            let completed_at: Option<DateTime<Utc>> = row.get("completed_at");
            let created_at: DateTime<Utc> = row.get("created_at");
            Step {
                id: row.get("id"),
                project_id: row.get("project_id"),
                objective_id: row.get("objective_id"),
                text: row.get("text"),
                done: row.get("done"),
                completed_at: completed_at.map(iso),
                created_at: iso(created_at),
            }
        })
        .collect())
}

/// Writes all steps in array order, deleting removed identifiers.
pub async fn write_steps(pool: &PgPool, steps: &[Step]) -> Result<(), sqlx::Error> {
    let mut tx = pool.begin().await?;
    lock_writes(&mut tx).await?;
    let ids: Vec<String> = steps.iter().map(|step| step.id.clone()).collect();
    sqlx::query("DELETE FROM steps WHERE id != ALL($1::text[])")
        .bind(&ids)
        .execute(&mut *tx)
        .await?;
    for (position, step) in steps.iter().enumerate() {
        let completed_at = parse_ts_opt(&step.completed_at)?;
        let created_at = parse_ts(&step.created_at)?;
        sqlx::query(
            "INSERT INTO steps (id, project_id, objective_id, text, done, completed_at, created_at, position)
             VALUES ($1,$2,$3,$4,$5,$6,$7,$8)
             ON CONFLICT (id) DO UPDATE SET
               project_id = EXCLUDED.project_id,
               objective_id = EXCLUDED.objective_id,
               text = EXCLUDED.text,
               done = EXCLUDED.done,
               completed_at = EXCLUDED.completed_at,
               created_at = EXCLUDED.created_at,
               position = EXCLUDED.position",
        )
        .bind(&step.id)
        .bind(&step.project_id)
        .bind(&step.objective_id)
        .bind(&step.text)
        .bind(step.done)
        .bind(completed_at)
        .bind(created_at)
        .bind(position as i32)
        .execute(&mut *tx)
        .await?;
    }
    tx.commit().await?;
    Ok(())
}

/// Reads all objectives.
pub async fn read_objectives(pool: &PgPool) -> Result<Vec<Objective>, sqlx::Error> {
    let rows = sqlx::query(
        "SELECT id, project_id, goal, outcome, priority, completed, completed_at, created_at
         FROM objectives",
    )
    .fetch_all(pool)
    .await?;
    Ok(rows
        .iter()
        .map(|row| {
            let completed_at: Option<DateTime<Utc>> = row.get("completed_at");
            let created_at: DateTime<Utc> = row.get("created_at");
            Objective {
                id: row.get("id"),
                project_id: row.get("project_id"),
                goal: row.get("goal"),
                outcome: row.get("outcome"),
                priority: row.get("priority"),
                completed: row.get("completed"),
                completed_at: completed_at.map(iso),
                created_at: iso(created_at),
            }
        })
        .collect())
}

/// Writes all objectives, deleting removed identifiers.
pub async fn write_objectives(pool: &PgPool, objectives: &[Objective]) -> Result<(), sqlx::Error> {
    let mut tx = pool.begin().await?;
    lock_writes(&mut tx).await?;
    let ids: Vec<String> = objectives
        .iter()
        .map(|objective| objective.id.clone())
        .collect();
    sqlx::query("DELETE FROM objectives WHERE id != ALL($1::text[])")
        .bind(&ids)
        .execute(&mut *tx)
        .await?;
    for objective in objectives {
        let completed_at = parse_ts_opt(&objective.completed_at)?;
        let created_at = parse_ts(&objective.created_at)?;
        sqlx::query(
            "INSERT INTO objectives (id, project_id, goal, outcome, priority, completed, completed_at, created_at)
             VALUES ($1,$2,$3,$4,$5,$6,$7,$8)
             ON CONFLICT (id) DO UPDATE SET
               project_id = EXCLUDED.project_id,
               goal = EXCLUDED.goal,
               outcome = EXCLUDED.outcome,
               priority = EXCLUDED.priority,
               completed = EXCLUDED.completed,
               completed_at = EXCLUDED.completed_at,
               created_at = EXCLUDED.created_at",
        )
        .bind(&objective.id)
        .bind(&objective.project_id)
        .bind(&objective.goal)
        .bind(&objective.outcome)
        .bind(objective.priority)
        .bind(objective.completed)
        .bind(completed_at)
        .bind(created_at)
        .execute(&mut *tx)
        .await?;
    }
    tx.commit().await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn removes_unsupported_channel_binding_option() {
        assert_eq!(
            sanitize_database_url("postgresql://u:p@h/db?sslmode=require&channel_binding=require"),
            "postgresql://u:p@h/db?sslmode=require"
        );
        assert_eq!(
            sanitize_database_url("postgresql://u:p@h/db"),
            "postgresql://u:p@h/db"
        );
    }
}
