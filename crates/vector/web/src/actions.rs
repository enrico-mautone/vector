//! Async command handlers shared by pages and modals.

use crate::api;
use crate::effects;
use crate::state::{AppCtx, ConfirmAction, ToastKind};
use leptos::task::spawn_local;

pub fn complete_step(ctx: AppCtx, project_id: String, step_id: String) {
    if !ctx.acquire_busy("step") {
        return;
    }
    spawn_local(async move {
        let result = api::complete_step(&project_id, &step_id).await;
        ctx.clear_busy("step");
        match result {
            Ok(_) => {
                ctx.toast("Step completato · +10 XP", ToastKind::Success);
                ctx.refresh_home();
                ctx.reload_projects();
            }
            Err(error) => ctx.handle_error(error),
        }
    });
}

pub fn toggle_custom_habit(ctx: AppCtx, habit_id: String) {
    if !ctx.acquire_busy("habit") {
        return;
    }
    spawn_local(async move {
        let result = api::toggle_habit(&habit_id).await;
        ctx.clear_busy("habit");
        match result {
            Ok(done) => {
                if done {
                    ctx.toast("Abitudine completata · +5 XP", ToastKind::Success);
                } else {
                    ctx.toast("Abitudine segnata come non fatta.", ToastKind::Info);
                }
                ctx.refresh_home();
                ctx.reload_habits();
            }
            Err(error) => ctx.handle_error(error),
        }
    });
}

pub fn toggle_step(ctx: AppCtx, step_id: String) {
    if !ctx.acquire_busy("step-toggle") {
        return;
    }
    spawn_local(async move {
        let result = api::toggle_step(&step_id).await;
        ctx.clear_busy("step-toggle");
        match result {
            Ok(()) => {
                ctx.toast("Stato del task aggiornato.", ToastKind::Success);
                ctx.refresh_home();
                ctx.reload_projects();
                ctx.reload_habits();
            }
            Err(error) => ctx.handle_error(error),
        }
    });
}

pub fn finish_project(ctx: AppCtx, project_id: String) {
    if !ctx.acquire_busy("finish-project") {
        return;
    }
    spawn_local(async move {
        let result = api::finish_project(&project_id).await;
        ctx.clear_busy("finish-project");
        match result {
            Ok(()) => {
                effects::confetti(80);
                ctx.toast("Progetto archiviato · +200 XP", ToastKind::Success);
                ctx.refresh_home();
                ctx.reload_projects();
                ctx.reload_habits();
            }
            Err(error) => ctx.handle_error(error),
        }
    });
}

pub fn finish_objective(ctx: AppCtx, objective_id: String) {
    if !ctx.acquire_busy("finish-objective") {
        return;
    }
    spawn_local(async move {
        let result = api::finish_objective(&objective_id).await;
        ctx.clear_busy("finish-objective");
        match result {
            Ok(()) => {
                effects::confetti(48);
                ctx.toast("Obiettivo completato · +50 XP", ToastKind::Success);
                ctx.refresh_home();
                ctx.reload_projects();
                ctx.reload_habits();
            }
            Err(error) => ctx.handle_error(error),
        }
    });
}

pub fn delete_step(ctx: AppCtx, step_id: String) {
    spawn_local(async move {
        match api::delete_step(&step_id).await {
            Ok(()) => {
                ctx.toast("Task eliminato.", ToastKind::Info);
                ctx.reload_projects();
                ctx.reload_habits();
            }
            Err(error) => ctx.handle_error(error),
        }
    });
}

pub fn delete_objective(ctx: AppCtx, objective_id: String) {
    spawn_local(async move {
        match api::delete_objective(&objective_id).await {
            Ok(()) => {
                ctx.toast("Obiettivo eliminato.", ToastKind::Info);
                ctx.refresh_home();
                ctx.reload_projects();
                ctx.reload_habits();
            }
            Err(error) => ctx.handle_error(error),
        }
    });
}

pub fn delete_habit(ctx: AppCtx, habit_id: String) {
    spawn_local(async move {
        match api::delete_habit(&habit_id).await {
            Ok(()) => {
                ctx.toast("Abitudine eliminata.", ToastKind::Info);
                ctx.refresh_home();
                ctx.reload_habits();
            }
            Err(error) => ctx.handle_error(error),
        }
    });
}

pub fn execute_confirm(ctx: AppCtx, action: ConfirmAction) {
    match action {
        ConfirmAction::DeleteStep(id) => delete_step(ctx, id),
        ConfirmAction::DeleteObjective(id) => delete_objective(ctx, id),
        ConfirmAction::FinishProject(id) => finish_project(ctx, id),
        ConfirmAction::DeleteHabit(id) => delete_habit(ctx, id),
    }
}
