//! Domain model and pure business rules. Original component C-004.
//!
//! This module holds the data shapes returned by the storage layer and the
//! calculations of the original `src/server.js` helpers. It performs no I/O.

use chrono::{Datelike, Duration, Local, NaiveDate, Utc};
use rand::Rng;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

/// Month labels of the yearly habit view.
pub const MONTH_NAMES: [&str; 12] = [
    "Gen", "Feb", "Mar", "Apr", "Mag", "Giu", "Lug", "Ago", "Set", "Ott", "Nov", "Dic",
];
/// Day labels of the weekly habit view.
pub const DAY_NAMES: [&str; 7] = ["Lun", "Mar", "Mer", "Gio", "Ven", "Sab", "Dom"];
/// Default urgency threshold in days.
pub const DEFAULT_URGENCY_THRESHOLD_DAYS: i32 = 2;

/// A project record. Optional fields are omitted when absent, as in JavaScript.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Project {
    /// Identifier.
    pub id: String,
    /// Display name.
    pub name: String,
    /// Priority, where 1 is the most important project.
    pub priority: i32,
    /// True only for an archived project.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub archived: Option<bool>,
    /// Optional description.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Optional economic value score from 1 to 5.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value_economic: Option<i32>,
    /// Optional opportunity score from 1 to 5.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value_opportunity: Option<i32>,
    /// Optional urgency score from 1 to 5.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value_urgency: Option<i32>,
    /// Optional effort score from 1 to 5.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value_effort: Option<i32>,
}

/// A habit record.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Habit {
    /// Identifier.
    pub id: String,
    /// Display name.
    pub name: String,
}

/// Top-level configuration returned by `/api/settings` and `/api/home`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Config {
    /// Urgency threshold in days.
    pub urgency_threshold_days: i32,
    /// Whether the priority gate is active.
    pub enforce_priority_order: bool,
    /// Whether the daily task limit gate is active.
    pub limit_daily_tasks_by_priority: bool,
    /// Projects in storage order.
    pub projects: Vec<Project>,
    /// Habits in storage order.
    pub habits: Vec<Habit>,
}

impl Config {
    /// Builds the default configuration with empty projects and habits.
    pub fn empty() -> Self {
        Self {
            urgency_threshold_days: DEFAULT_URGENCY_THRESHOLD_DAYS,
            enforce_priority_order: true,
            limit_daily_tasks_by_priority: true,
            projects: Vec::new(),
            habits: Vec::new(),
        }
    }
}

/// A user row used by authentication.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct User {
    /// Identifier.
    pub id: String,
    /// Lowercase email address.
    pub email: String,
    /// Bcrypt password hash.
    pub password_hash: String,
}

/// One step logged for a project on a day.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LoggedStep {
    /// Step identifier.
    pub step_id: String,
    /// Minutes spent; the product records zero.
    pub minutes: i64,
}

/// Project data of a daily log entry.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ProjectLog {
    /// Logged steps.
    pub steps: Vec<LoggedStep>,
}

/// One daily log entry.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LogEntry {
    /// Local date string `YYYY-MM-DD`.
    pub date: String,
    /// Logged steps grouped by project identifier.
    pub projects: HashMap<String, ProjectLog>,
    /// Habit completion grouped by habit identifier.
    pub habits: HashMap<String, bool>,
}

impl LogEntry {
    /// Creates an empty entry for one date.
    pub fn empty(date: &str) -> Self {
        Self {
            date: date.to_string(),
            projects: HashMap::new(),
            habits: HashMap::new(),
        }
    }
}

/// A step belonging to an objective.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Step {
    /// Identifier.
    pub id: String,
    /// Owning project identifier.
    pub project_id: String,
    /// Owning objective identifier.
    pub objective_id: Option<String>,
    /// Step text.
    pub text: String,
    /// Completion flag.
    pub done: bool,
    /// Completion timestamp in ISO form, or null.
    pub completed_at: Option<String>,
    /// Creation timestamp in ISO form.
    pub created_at: String,
}

/// An objective belonging to a project.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Objective {
    /// Identifier.
    pub id: String,
    /// Owning project identifier.
    pub project_id: String,
    /// Goal text.
    pub goal: String,
    /// Expected outcome text.
    pub outcome: String,
    /// Priority, where 1 is the next active objective.
    pub priority: i32,
    /// Completion flag.
    pub completed: bool,
    /// Completion timestamp in ISO form, or null.
    pub completed_at: Option<String>,
    /// Creation timestamp in ISO form.
    pub created_at: String,
}

/// An action row of the home page.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ActionProject {
    /// Project fields.
    #[serde(flatten)]
    pub project: Project,
    /// Whether at least one step was logged today.
    pub done_today: bool,
    /// Days since the last logged step, or null.
    pub days_since: Option<i64>,
    /// Whether the project is urgent today.
    pub urgent: bool,
    /// Whether the project can receive work now.
    pub workable: bool,
    /// Whether the project has at least one step in the backlog.
    pub has_backlog: bool,
    /// Next open step identifier.
    pub next_step_id: Option<String>,
    /// Next open step text.
    pub next_step_text: Option<String>,
    /// Active objective identifier.
    pub active_objective_id: Option<String>,
    /// Active objective goal.
    pub active_objective_goal: Option<String>,
    /// Active objective outcome.
    pub active_objective_outcome: Option<String>,
    /// Whether the active objective has only completed steps.
    pub objective_complete: bool,
    /// Whether every objective of the project is completed.
    pub all_objectives_done: bool,
    /// Whether the active objective has no steps.
    pub active_objective_empty: bool,
    /// Priority rank among active projects, or null.
    pub priority_rank: Option<usize>,
    /// Daily task limit for this rank.
    pub daily_task_limit: i64,
    /// Steps completed today for the project.
    pub completed_today_count: usize,
}

/// A habit row of the home page.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HabitStatus {
    /// Habit fields.
    #[serde(flatten)]
    pub habit: Habit,
    /// Whether the habit is done today.
    pub done_today: bool,
    /// Consecutive days up to today.
    pub streak: i64,
}

/// A heatmap column label.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct HeatmapColumn {
    /// Label text.
    pub label: String,
}

/// One heatmap cell.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct HeatmapCell {
    /// Intensity level from 0 to 4.
    pub level: i32,
    /// Tooltip title.
    pub title: String,
}

/// One heatmap row.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct HeatmapRow {
    /// Habit.
    pub habit: Habit,
    /// Cells in column order.
    pub cells: Vec<HeatmapCell>,
}

/// A validated gate violation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PriorityViolation {
    /// Name of the project that must receive work first.
    pub blocking_project: String,
    /// Name of the blocked project.
    pub blocked_project: String,
}

/// A daily limit violation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LimitViolation {
    /// Priority rank of the project.
    pub rank: i64,
    /// Daily limit for that rank.
    pub limit: i64,
}

/// Returns the current UTC date string `YYYY-MM-DD`.
pub fn today_str() -> String {
    Utc::now().date_naive().format("%Y-%m-%d").to_string()
}

/// Returns the current timestamp in JavaScript ISO form with milliseconds.
pub fn now_iso() -> String {
    Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Millis, true)
}

fn base36(mut value: u128) -> String {
    if value == 0 {
        return "0".to_string();
    }
    let mut digits = Vec::new();
    while value > 0 {
        let digit = (value % 36) as u8;
        digits.push(if digit < 10 {
            b'0' + digit
        } else {
            b'a' + digit - 10
        });
        value /= 36;
    }
    digits.reverse();
    String::from_utf8(digits).unwrap_or_default()
}

/// Generates an identifier with the same shape as the original helper.
pub fn generate_id() -> String {
    let millis = Utc::now().timestamp_millis().max(0) as u128;
    let mut id = base36(millis);
    let mut rng = rand::thread_rng();
    for _ in 0..5 {
        let digit = rng.gen_range(0..36);
        id.push(if digit < 10 {
            (b'0' + digit) as char
        } else {
            (b'a' + digit - 10) as char
        });
    }
    id
}

/// Formats a naive date as `YYYY-MM-DD`.
pub fn ymd(date: NaiveDate) -> String {
    date.format("%Y-%m-%d").to_string()
}

/// Parses a date string as `YYYY-MM-DD`.
pub fn parse_date(value: &str) -> Option<NaiveDate> {
    NaiveDate::parse_from_str(value, "%Y-%m-%d").ok()
}

/// Rounds the difference in days between two date strings.
pub fn days_between(earlier: &str, later: &str) -> Option<i64> {
    let first = parse_date(earlier)?;
    let second = parse_date(later)?;
    Some((second - first).num_days())
}

/// Returns the current local year.
pub fn local_year() -> i32 {
    Local::now().year()
}

/// Returns the current local date.
pub fn local_date() -> NaiveDate {
    Local::now().date_naive()
}

/// Returns the number of days in a month. `month_index` is zero-based.
pub fn days_in_month(year: i32, month_index: u32) -> u32 {
    let (next_year, next_month) = if month_index == 11 {
        (year + 1, 1)
    } else {
        (year, month_index + 2)
    };
    let first_next = NaiveDate::from_ymd_opt(next_year, next_month, 1)
        .unwrap_or_else(|| NaiveDate::from_ymd_opt(year, month_index + 1, 1).unwrap_or_default());
    (first_next - Duration::days(1)).day()
}

/// Returns the Monday of the week that contains `date`.
pub fn start_of_week(date: NaiveDate) -> NaiveDate {
    let offset = date.weekday().num_days_from_monday() as i64;
    date - Duration::days(offset)
}

/// Returns the habit intensity level for a fraction.
pub fn level_from_fraction(done: usize, total: usize) -> i32 {
    if done == 0 {
        return 0;
    }
    let frac = done as f64 / total as f64;
    if frac >= 1.0 {
        4
    } else if frac >= 0.66 {
        3
    } else if frac >= 0.33 {
        2
    } else {
        1
    }
}

/// Finds a log entry by date.
pub fn get_entry<'a>(log: &'a [LogEntry], date: &str) -> Option<&'a LogEntry> {
    log.iter().find(|entry| entry.date == date)
}

/// Returns the steps logged today for a project.
pub fn steps_logged_today(today_entry: Option<&LogEntry>, project_id: &str) -> Vec<LoggedStep> {
    today_entry
        .and_then(|entry| entry.projects.get(project_id))
        .map(|project| project.steps.clone())
        .unwrap_or_default()
}

/// Splits bulk text into trimmed non-empty step strings.
pub fn parse_bulk_steps(text: &str) -> Vec<String> {
    text.split(['\n', ';'])
        .map(|part| part.trim().to_string())
        .filter(|part| !part.is_empty())
        .collect()
}

/// Returns active projects ordered by priority.
pub fn active_projects_by_priority<'a>(config: &'a Config, steps: &[Step]) -> Vec<&'a Project> {
    let mut active: Vec<&Project> = config
        .projects
        .iter()
        .filter(|project| {
            project.archived != Some(true) && steps.iter().any(|step| step.project_id == project.id)
        })
        .collect();
    active.sort_by_key(|project| project.priority);
    active
}

/// Returns open objectives of a project ordered by priority.
pub fn active_objectives_by_priority<'a>(
    objectives: &'a [Objective],
    project_id: &str,
) -> Vec<&'a Objective> {
    let mut active: Vec<&Objective> = objectives
        .iter()
        .filter(|objective| objective.project_id == project_id && !objective.completed)
        .collect();
    active.sort_by_key(|objective| objective.priority);
    active
}

/// Returns the daily step limit for a priority rank.
pub fn daily_task_limit_for_rank(rank: usize) -> i64 {
    let limit = 6 - rank as i64;
    if limit > 0 {
        limit
    } else {
        0
    }
}

/// Checks the priority gate for one project.
pub fn check_priority_gate(
    config: &Config,
    logged_counts: &HashMap<String, usize>,
    steps: &[Step],
    project_id: &str,
) -> Option<PriorityViolation> {
    let sorted = active_projects_by_priority(config, steps);
    let target_index = sorted.iter().position(|project| project.id == project_id)?;
    if target_index == 0 {
        return None;
    }
    for project in &sorted[..target_index] {
        let has_steps = logged_counts.get(&project.id).copied().unwrap_or(0) > 0;
        if !has_steps {
            return Some(PriorityViolation {
                blocking_project: project.name.clone(),
                blocked_project: sorted[target_index].name.clone(),
            });
        }
    }
    None
}

/// Checks the daily task limit gate for one project.
pub fn check_daily_task_limit_gate(
    config: &Config,
    steps: &[Step],
    done_counts: &HashMap<String, usize>,
    project_id: &str,
) -> Option<LimitViolation> {
    let ranked = active_projects_by_priority(config, steps);
    let position = ranked.iter().position(|project| project.id == project_id)?;
    let rank = position + 1;
    let limit = daily_task_limit_for_rank(rank);
    let done_today = done_counts.get(project_id).copied().unwrap_or(0);
    if done_today as i64 >= limit {
        Some(LimitViolation {
            rank: rank as i64,
            limit,
        })
    } else {
        None
    }
}

/// Returns the last date up to `today` with a logged step for a project.
pub fn last_done_date(log: &[LogEntry], project_id: &str, today: &str) -> Option<String> {
    let mut entries: Vec<&LogEntry> = log
        .iter()
        .filter(|entry| entry.date.as_str() <= today)
        .collect();
    entries.sort_by(|left, right| right.date.cmp(&left.date));
    for entry in entries {
        if let Some(project) = entry.projects.get(project_id) {
            if !project.steps.is_empty() {
                return Some(entry.date.clone());
            }
        }
    }
    None
}

/// Returns consecutive days up to `today` with the habit done.
pub fn habit_streak(log: &[LogEntry], habit_id: &str, today: &str) -> i64 {
    let mut streak = 0;
    let mut cursor = match parse_date(today) {
        Some(date) => date,
        None => return 0,
    };
    loop {
        let date_str = ymd(cursor);
        let done = get_entry(log, &date_str)
            .and_then(|entry| entry.habits.get(habit_id).copied())
            .unwrap_or(false);
        if done {
            streak += 1;
            cursor -= Duration::days(1);
        } else {
            break;
        }
    }
    streak
}

/// Builds the set of done dates for each habit.
pub fn build_habit_done_map(config: &Config, log: &[LogEntry]) -> HashMap<String, HashSet<String>> {
    let mut map: HashMap<String, HashSet<String>> = config
        .habits
        .iter()
        .map(|habit| (habit.id.clone(), HashSet::new()))
        .collect();
    for entry in log {
        for habit in &config.habits {
            if entry.habits.get(&habit.id).copied().unwrap_or(false) {
                map.entry(habit.id.clone())
                    .or_default()
                    .insert(entry.date.clone());
            }
        }
    }
    map
}

/// Builds the yearly habit view.
pub fn build_year_view(
    habits: &[Habit],
    done_map: &HashMap<String, HashSet<String>>,
    year: i32,
) -> (Vec<HeatmapColumn>, Vec<HeatmapRow>) {
    let columns = MONTH_NAMES
        .iter()
        .map(|name| HeatmapColumn {
            label: (*name).to_string(),
        })
        .collect();
    let rows = habits
        .iter()
        .map(|habit| {
            let empty = HashSet::new();
            let done_dates = done_map.get(&habit.id).unwrap_or(&empty);
            let cells = MONTH_NAMES
                .iter()
                .enumerate()
                .map(|(month_idx, _)| {
                    let total = days_in_month(year, month_idx as u32);
                    let mut done = 0usize;
                    for day in 1..=total {
                        let date = format!("{year}-{:02}-{day:02}", month_idx + 1);
                        if done_dates.contains(&date) {
                            done += 1;
                        }
                    }
                    HeatmapCell {
                        level: level_from_fraction(done, total as usize),
                        title: format!("{done}/{total} giorni"),
                    }
                })
                .collect();
            HeatmapRow {
                habit: habit.clone(),
                cells,
            }
        })
        .collect();
    (columns, rows)
}

/// Builds the monthly habit view. `month` is one-based.
pub fn build_month_view(
    habits: &[Habit],
    done_map: &HashMap<String, HashSet<String>>,
    year: i32,
    month: u32,
) -> (Vec<HeatmapColumn>, Vec<HeatmapRow>) {
    let month_index = month.saturating_sub(1);
    let month_number = month_index + 1;
    let total_days = days_in_month(year, month_index);
    let last_day = NaiveDate::from_ymd_opt(year, month_number, total_days)
        .unwrap_or_else(|| NaiveDate::from_ymd_opt(year, month_number, 1).unwrap_or_default());
    let first_day = NaiveDate::from_ymd_opt(year, month_number, 1).unwrap_or(last_day);
    let mut weeks = Vec::new();
    let mut cursor = start_of_week(first_day);
    while cursor <= last_day {
        weeks.push((cursor, cursor + Duration::days(6)));
        cursor += Duration::days(7);
    }
    let columns = weeks
        .iter()
        .map(|(start, end)| {
            let shown_start = if start.month() == month_number {
                *start
            } else {
                first_day
            };
            let shown_end = if end.month() == month_number {
                *end
            } else {
                last_day
            };
            HeatmapColumn {
                label: format!("{}-{}", shown_start.day(), shown_end.day()),
            }
        })
        .collect();
    let rows = habits
        .iter()
        .map(|habit| {
            let empty = HashSet::new();
            let done_dates = done_map.get(&habit.id).unwrap_or(&empty);
            let cells = weeks
                .iter()
                .map(|(start, end)| {
                    let mut done = 0usize;
                    let mut total = 0usize;
                    let mut day = *start;
                    while day <= *end {
                        if day.month() == month_number {
                            total += 1;
                            if done_dates.contains(&ymd(day)) {
                                done += 1;
                            }
                        }
                        day += Duration::days(1);
                    }
                    HeatmapCell {
                        level: level_from_fraction(done, if total == 0 { 1 } else { total }),
                        title: format!("{done}/{total} giorni"),
                    }
                })
                .collect();
            HeatmapRow {
                habit: habit.clone(),
                cells,
            }
        })
        .collect();
    (columns, rows)
}

/// Builds the weekly habit view starting on Monday.
pub fn build_week_view(
    habits: &[Habit],
    done_map: &HashMap<String, HashSet<String>>,
    week_start: NaiveDate,
) -> (Vec<HeatmapColumn>, Vec<HeatmapRow>) {
    let days: Vec<NaiveDate> = (0..7)
        .map(|offset| week_start + Duration::days(offset))
        .collect();
    let columns = days
        .iter()
        .enumerate()
        .map(|(index, day)| HeatmapColumn {
            label: format!("{} {}/{}", DAY_NAMES[index], day.day(), day.month()),
        })
        .collect();
    let rows = habits
        .iter()
        .map(|habit| {
            let empty = HashSet::new();
            let done_dates = done_map.get(&habit.id).unwrap_or(&empty);
            let cells = days
                .iter()
                .map(|day| {
                    let date = ymd(*day);
                    let done = done_dates.contains(&date);
                    HeatmapCell {
                        level: if done { 4 } else { 0 },
                        title: date,
                    }
                })
                .collect();
            HeatmapRow {
                habit: habit.clone(),
                cells,
            }
        })
        .collect();
    (columns, rows)
}

/// Computes the home page rows for a given day.
pub fn build_home_data(
    config: &Config,
    log: &[LogEntry],
    steps: &[Step],
    objectives: &[Objective],
    today: &str,
) -> (Vec<ActionProject>, Vec<HabitStatus>) {
    let today_entry = get_entry(log, today);
    let ranked = active_projects_by_priority(config, steps);
    let rank_by_id: HashMap<&str, usize> = ranked
        .iter()
        .enumerate()
        .map(|(index, project)| (project.id.as_str(), index + 1))
        .collect();
    let mut all_active: Vec<&Project> = config
        .projects
        .iter()
        .filter(|project| project.archived != Some(true))
        .collect();
    all_active.sort_by_key(|project| project.priority);

    let mut prior_all_done = true;
    let mut actions: Vec<ActionProject> = Vec::new();
    for project in all_active {
        let rank = rank_by_id.get(project.id.as_str()).copied();
        let has_backlog = rank.is_some();
        let completed_today_count = steps_logged_today(today_entry, &project.id).len();
        let done_today = completed_today_count > 0;
        let last = last_done_date(log, &project.id, today);
        let days_since = last.as_deref().and_then(|date| days_between(date, today));
        let urgent = has_backlog
            && !done_today
            && days_since.is_none_or(|days| days >= i64::from(config.urgency_threshold_days));
        let project_objectives: Vec<&Objective> = objectives
            .iter()
            .filter(|objective| objective.project_id == project.id)
            .collect();
        let active_objectives = active_objectives_by_priority(objectives, &project.id);
        let active_objective = if has_backlog {
            active_objectives.first().copied()
        } else {
            None
        };
        let objective_steps: Vec<&Step> = match active_objective {
            Some(objective) => steps
                .iter()
                .filter(|step| step.objective_id.as_deref() == Some(objective.id.as_str()))
                .collect(),
            None => Vec::new(),
        };
        let next_step =
            active_objective.and_then(|_| objective_steps.iter().find(|step| !step.done));
        let objective_complete = has_backlog
            && active_objective.is_some()
            && !objective_steps.is_empty()
            && next_step.is_none();
        let all_objectives_done =
            has_backlog && !project_objectives.is_empty() && active_objectives.is_empty();
        let active_objective_empty =
            has_backlog && active_objective.is_some() && objective_steps.is_empty();
        let workable = has_backlog && prior_all_done;
        if has_backlog {
            prior_all_done = prior_all_done && done_today;
        }
        actions.push(ActionProject {
            project: project.clone(),
            done_today,
            days_since,
            urgent,
            workable,
            has_backlog,
            next_step_id: next_step.map(|step| step.id.clone()),
            next_step_text: next_step.map(|step| step.text.clone()),
            active_objective_id: active_objective.map(|objective| objective.id.clone()),
            active_objective_goal: active_objective.map(|objective| objective.goal.clone()),
            active_objective_outcome: active_objective.map(|objective| objective.outcome.clone()),
            objective_complete,
            all_objectives_done,
            active_objective_empty,
            priority_rank: rank,
            daily_task_limit: rank.map(daily_task_limit_for_rank).unwrap_or(0),
            completed_today_count,
        });
    }
    actions.sort_by(|left, right| {
        right
            .has_backlog
            .cmp(&left.has_backlog)
            .then_with(|| left.project.priority.cmp(&right.project.priority))
    });

    let habits_status = config
        .habits
        .iter()
        .map(|habit| HabitStatus {
            habit: habit.clone(),
            done_today: today_entry
                .and_then(|entry| entry.habits.get(&habit.id).copied())
                .unwrap_or(false),
            streak: habit_streak(log, &habit.id, today),
        })
        .collect();
    (actions, habits_status)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn date(year: i32, month: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(year, month, day).unwrap()
    }

    #[test]
    fn parses_bulk_steps_with_semicolons_and_newlines() {
        assert_eq!(
            parse_bulk_steps(" uno ; due\n\n tre ;"),
            vec!["uno".to_string(), "due".to_string(), "tre".to_string()]
        );
    }

    #[test]
    fn computes_week_start_on_monday() {
        assert_eq!(start_of_week(date(2026, 12, 28)), date(2026, 12, 28));
        assert_eq!(start_of_week(date(2027, 1, 3)), date(2026, 12, 28));
        assert_eq!(start_of_week(date(2026, 12, 27)), date(2026, 12, 21));
    }

    #[test]
    fn computes_levels_like_original() {
        assert_eq!(level_from_fraction(0, 30), 0);
        assert_eq!(level_from_fraction(1, 100), 1);
        assert_eq!(level_from_fraction(33, 100), 2);
        assert_eq!(level_from_fraction(66, 100), 3);
        assert_eq!(level_from_fraction(100, 100), 4);
    }

    #[test]
    fn computes_days_in_month_including_leap_year() {
        assert_eq!(days_in_month(2024, 1), 29);
        assert_eq!(days_in_month(2026, 1), 28);
        assert_eq!(days_in_month(2026, 11), 31);
        assert_eq!(days_in_month(2026, 0), 31);
    }

    #[test]
    fn generates_identifier_with_expected_shape() {
        let id = generate_id();
        assert!(id.len() >= 9);
        assert!(id
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit()));
    }

    #[test]
    fn computes_daily_limit() {
        assert_eq!(daily_task_limit_for_rank(1), 5);
        assert_eq!(daily_task_limit_for_rank(5), 1);
        assert_eq!(daily_task_limit_for_rank(6), 0);
    }

    #[test]
    fn builds_yearly_and_weekly_views() {
        let habits = vec![Habit {
            id: "h1".into(),
            name: "Lettura".into(),
        }];
        let mut done = HashMap::new();
        done.insert("h1".to_string(), HashSet::from(["2026-01-01".to_string()]));
        let (columns, rows) = build_year_view(&habits, &done, 2026);
        assert_eq!(columns.len(), 12);
        assert_eq!(rows[0].cells[0].title, "1/31 giorni");
        assert_eq!(rows[0].cells[0].level, 1);
        let (week_columns, week_rows) =
            build_week_view(&habits, &done, start_of_week(date(2026, 1, 1)));
        assert_eq!(week_columns.len(), 7);
        assert_eq!(week_columns[0].label, "Lun 29/12");
        assert_eq!(week_rows[0].cells[3].level, 4);
    }

    #[test]
    fn builds_month_view_with_partial_weeks() {
        let habits = vec![Habit {
            id: "h1".into(),
            name: "Sport".into(),
        }];
        let mut done = HashMap::new();
        done.insert("h1".to_string(), HashSet::from(["2026-12-01".to_string()]));
        let (columns, rows) = build_month_view(&habits, &done, 2026, 12);
        assert_eq!(columns.len(), 5);
        assert_eq!(columns[0].label, "1-6");
        assert_eq!(columns[4].label, "28-31");
        assert_eq!(rows[0].cells[0].title, "1/6 giorni");
    }
}
