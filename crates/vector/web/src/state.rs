//! Application state, routing, toasts, modals and session lifecycle.

use crate::api::{self, ApiError, Config, HomeData, ProjectWithObjectives};
use crate::format;
use gloo_timers::future::TimeoutFuture;
use leptos::prelude::*;
use leptos::task::spawn_local;
use wasm_bindgen::JsValue;
use web_sys::window;

pub const THEME_KEY: &str = "vector_theme";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Route {
    Home,
    Projects,
    Habits,
    Archived,
    Settings,
}

impl Route {
    pub fn from_path(path: &str) -> Self {
        let trimmed = path.trim_end_matches('/');
        match trimmed {
            "/projects" => Route::Projects,
            "/habits" => Route::Habits,
            "/archived" => Route::Archived,
            "/settings" => Route::Settings,
            _ => Route::Home,
        }
    }

    pub fn path(self) -> &'static str {
        match self {
            Route::Home => "/",
            Route::Projects => "/projects",
            Route::Habits => "/habits",
            Route::Archived => "/archived",
            Route::Settings => "/settings",
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Route::Home => "Oggi",
            Route::Projects => "Progetti",
            Route::Habits => "Abitudini",
            Route::Archived => "Archiviati",
            Route::Settings => "Impostazioni",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToastKind {
    Info,
    Success,
    Error,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Toast {
    pub id: u64,
    pub message: String,
    pub kind: ToastKind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HabitViewKind {
    Year,
    Month,
    Week,
}

impl HabitViewKind {
    pub fn as_str(self) -> &'static str {
        match self {
            HabitViewKind::Year => "year",
            HabitViewKind::Month => "month",
            HabitViewKind::Week => "week",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct HabitSel {
    pub view: HabitViewKind,
    pub year: Option<i32>,
    pub month: Option<String>,
    pub week: Option<String>,
}

impl Default for HabitSel {
    fn default() -> Self {
        Self {
            view: HabitViewKind::Year,
            year: None,
            month: None,
            week: None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConfirmTone {
    Danger,
    Primary,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ConfirmAction {
    DeleteStep(String),
    DeleteObjective(String),
    DeleteHabit(String),
    FinishProject(String),
}

#[derive(Clone, Debug, PartialEq)]
pub enum Modal {
    Confirm {
        title: String,
        message: String,
        confirm_label: String,
        tone: ConfirmTone,
        action: ConfirmAction,
    },
    Project {
        project_id: Option<String>,
    },
    Objective {
        project_id: String,
        objective_id: Option<String>,
    },
    Step {
        project_id: String,
        objective_id: String,
        step_id: Option<String>,
    },
    BulkSteps {
        project_id: String,
        objective_id: String,
    },
    MoveStep {
        step_id: String,
        project_id: String,
        current_objective_id: String,
        objectives: Vec<(String, String)>,
    },
    Habit {
        habit_id: Option<String>,
        name: String,
    },
}

#[derive(Clone, Copy)]
pub struct AppCtx {
    pub token: RwSignal<String>,
    pub email: RwSignal<String>,
    pub route: RwSignal<Route>,
    pub theme_pref: RwSignal<String>,
    pub home: RwSignal<Option<HomeData>>,
    pub projects_tick: RwSignal<u32>,
    pub habits_tick: RwSignal<u32>,
    pub projects: RwSignal<Option<Vec<ProjectWithObjectives>>>,
    pub settings: RwSignal<Option<Config>>,
    pub open_project: RwSignal<Option<String>>,
    pub habit_sel: RwSignal<HabitSel>,
    pub sidebar_open: RwSignal<bool>,
    pub sidebar_collapsed: RwSignal<bool>,
    pub modal: RwSignal<Option<Modal>>,
    pub toasts: RwSignal<Vec<Toast>>,
    pub busy: RwSignal<Option<String>>,
}

pub fn resolved_theme(pref: &str) -> &'static str {
    match pref {
        "light" => "light",
        "dark" => "dark",
        _ => {
            let dark = window()
                .and_then(|window| {
                    window
                        .match_media("(prefers-color-scheme: dark)")
                        .ok()
                        .flatten()
                })
                .map(|query| query.matches())
                .unwrap_or(false);
            if dark {
                "dark"
            } else {
                "light"
            }
        }
    }
}

pub fn stored_theme_pref() -> String {
    window()
        .and_then(|window| window.local_storage().ok().flatten())
        .and_then(|storage| storage.get_item(THEME_KEY).ok().flatten())
        .unwrap_or_else(|| "system".to_string())
}

pub fn apply_theme_dom(pref: &str) {
    let resolved = resolved_theme(pref);
    if let Some(root) = window()
        .and_then(|window| window.document())
        .and_then(|doc| doc.document_element())
    {
        let _ = root.set_attribute("data-theme", resolved);
        let _ = root.set_attribute("data-theme-pref", pref);
    }
}

impl AppCtx {
    pub fn new() -> Self {
        let theme = stored_theme_pref();
        apply_theme_dom(&theme);
        let path = format::current_path();
        Self {
            token: RwSignal::new(api::get_token()),
            email: RwSignal::new(api::get_email()),
            route: RwSignal::new(Route::from_path(&path)),
            theme_pref: RwSignal::new(theme),
            home: RwSignal::new(None),
            projects_tick: RwSignal::new(0),
            habits_tick: RwSignal::new(0),
            projects: RwSignal::new(None),
            settings: RwSignal::new(None),
            open_project: RwSignal::new(None),
            habit_sel: RwSignal::new(HabitSel::default()),
            sidebar_open: RwSignal::new(false),
            sidebar_collapsed: RwSignal::new(false),
            modal: RwSignal::new(None),
            toasts: RwSignal::new(Vec::new()),
            busy: RwSignal::new(None),
        }
    }

    pub fn navigate(&self, route: Route) {
        if self.route.get_untracked() != route || format::current_path() != route.path() {
            if let Some(history) = window().and_then(|window| window.history().ok()) {
                let _ = history.push_state_with_url(&JsValue::NULL, "", Some(route.path()));
            }
            self.route.set(route);
            self.sidebar_open.set(false);
            if let Some(window) = window() {
                window.scroll_to_with_x_and_y(0.0, 0.0);
            }
        }
    }

    pub fn toast(&self, message: impl Into<String>, kind: ToastKind) {
        let id = format::static_id();
        let toast = Toast {
            id,
            message: message.into(),
            kind,
        };
        self.toasts.update(|list| list.push(toast));
        let ctx = *self;
        spawn_local(async move {
            TimeoutFuture::new(4200).await;
            ctx.dismiss_toast(id);
        });
    }

    pub fn dismiss_toast(&self, id: u64) {
        self.toasts
            .update(|list| list.retain(|toast| toast.id != id));
    }

    pub fn open_modal(&self, modal: Modal) {
        self.modal.set(Some(modal));
    }

    pub fn close_modal(&self) {
        self.modal.set(None);
    }

    pub fn confirm(
        &self,
        title: impl Into<String>,
        message: impl Into<String>,
        confirm_label: impl Into<String>,
        tone: ConfirmTone,
        action: ConfirmAction,
    ) {
        self.open_modal(Modal::Confirm {
            title: title.into(),
            message: message.into(),
            confirm_label: confirm_label.into(),
            tone,
            action,
        });
    }

    pub fn handle_error(&self, error: ApiError) {
        if error.status == 401 && !self.token.get_untracked().is_empty() {
            self.expire_session();
        } else {
            self.toast(error.message, ToastKind::Error);
        }
    }

    pub fn expire_session(&self) {
        api::clear_session();
        self.token.set(String::new());
        self.email.set(String::new());
        self.home.set(None);
        self.modal.set(None);
        self.toast(
            "Sessione scaduta o non valida. Accedi di nuovo.",
            ToastKind::Error,
        );
        self.navigate(Route::Home);
    }

    pub fn logout(&self) {
        api::clear_session();
        self.token.set(String::new());
        self.email.set(String::new());
        self.home.set(None);
        self.projects.set(None);
        self.settings.set(None);
        self.modal.set(None);
        self.toast("A presto. Sessione chiusa.", ToastKind::Info);
        if let Some(history) = window().and_then(|window| window.history().ok()) {
            let _ = history.push_state_with_url(&JsValue::NULL, "", Some("/"));
        }
        self.route.set(Route::Home);
    }

    pub fn refresh_home(&self) {
        let ctx = *self;
        spawn_local(async move {
            match api::fetch_home().await {
                Ok(home) => {
                    ctx.home.set(Some(home));
                }
                Err(error) => ctx.handle_error(error),
            }
        });
    }

    pub fn reload_projects(&self) {
        self.projects_tick
            .update(|tick| *tick = tick.wrapping_add(1));
    }

    pub fn reload_habits(&self) {
        self.habits_tick.update(|tick| *tick = tick.wrapping_add(1));
    }

    pub fn open_project_page(&self, project_id: String) {
        self.open_project.set(Some(project_id));
        self.navigate(Route::Projects);
    }

    pub fn set_theme(&self, pref: &str) {
        if let Some(storage) = window().and_then(|window| window.local_storage().ok().flatten()) {
            let _ = storage.set_item(THEME_KEY, pref);
        }
        apply_theme_dom(pref);
        self.theme_pref.set(pref.to_string());
    }

    pub fn toggle_theme(&self) {
        let next = if resolved_theme(&self.theme_pref.get_untracked()) == "dark" {
            "light"
        } else {
            "dark"
        };
        self.set_theme(next);
    }

    pub fn clear_busy(&self, key: &str) {
        let mut current = self.busy.get_untracked();
        if current.as_deref() == Some(key) {
            current = None;
            self.busy.set(current);
        }
    }

    pub fn acquire_busy(&self, key: &str) -> bool {
        if self.busy.get_untracked().is_some() {
            return false;
        }
        self.busy.set(Some(key.to_string()));
        true
    }
}
