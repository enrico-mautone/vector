//! Shared UI components.

use crate::actions;
use crate::api::{
    is_system_habit, system_habit_subtitle, value_score, value_score_dollars, ActionProject,
    HabitStatus, Project,
};
use crate::format;
use crate::icons;
use crate::state::{AppCtx, ConfirmAction, ConfirmTone, Modal};
use leptos::prelude::*;

#[component]
pub fn Icon(name: &'static str) -> impl IntoView {
    view! { <span class="ico" inner_html=icons::svg(name)></span> }
}

#[component]
pub fn BrandMark(#[prop(default = 38)] size: u32) -> impl IntoView {
    view! {
        <span class="brand-mark" style=format!("width:{size}px;height:{size}px") aria-hidden="true">
            <svg viewBox="0 0 32 32" fill="none">
                <circle cx="16" cy="16" r="10" stroke="currentColor" stroke-width="2"/>
                <path d="M20.5 11.5 17.2 17.2 11.5 20.5 14.8 14.8Z" fill="currentColor"/>
            </svg>
        </span>
    }
}

#[component]
pub fn HabitRow(habit: HabitStatus) -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let system = is_system_habit(&habit.id);
    let done = habit.done_today;
    let streak = habit.streak;
    let row_class = format!(
        "habit-row{}{}",
        if done { " done" } else { "" },
        if system { " system" } else { "" }
    );
    let sub = if system {
        system_habit_subtitle(&habit.id).to_string()
    } else if done {
        "Fatto oggi · +5 XP".to_string()
    } else {
        "Completa oggi per +5 XP".to_string()
    };
    let id = habit.id.clone();
    let name = habit.name.clone();
    let check = if system {
        let style = if done {
            "background:linear-gradient(135deg,#0284c7,#38bdf8);border-color:transparent;color:#fff"
        } else {
            ""
        };
        view! {
            <span class="habit-check auto" style=style aria-hidden="true">
                <Icon name=if done { "check" } else { "refresh" }/>
            </span>
        }
        .into_any()
    } else {
        let toggle_id = id.clone();
        view! {
            <button
                type="button"
                class="habit-check"
                aria-pressed=if done { "true" } else { "false" }
                aria-label=format!("{}: {}", if done { "Segna come non fatta" } else { "Segna come fatta" }, name)
                on:click=move |_| actions::toggle_custom_habit(ctx, toggle_id.clone())
            >
                <Icon name="check"/>
            </button>
        }
        .into_any()
    };
    let streak_badge = (streak > 0).then(|| {
        let class = if streak >= 3 {
            "habit-streak hot"
        } else {
            "habit-streak"
        };
        let title = if streak == 1 {
            "Serie di 1 giorno".to_string()
        } else {
            format!("Serie di {streak} giorni")
        };
        view! {
            <span class=class title=title>
                <Icon name="flame"/>
                {streak}
            </span>
        }
    });
    view! {
        <div class=row_class>
            {check}
            <div class="habit-info">
                <div class="habit-name">
                    {name}
                    {system.then(|| view! { <span class="badge badge-auto"><Icon name="sparkles"/>"Auto"</span> })}
                </div>
                <div class="habit-sub">{sub}</div>
            </div>
            {streak_badge}
        </div>
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Cta {
    Step,
    Objective,
    AddStep,
    Finish,
    Limit,
}

pub(crate) fn cta_for(action: &ActionProject) -> Option<Cta> {
    if !(action.has_backlog && action.workable) {
        return None;
    }
    let limit_reached = action.done_today
        && action.priority_rank.is_some()
        && action.daily_task_limit > 0
        && action.completed_today_count as i64 >= action.daily_task_limit;
    if action.next_step_id.is_some() {
        if limit_reached {
            Some(Cta::Limit)
        } else {
            Some(Cta::Step)
        }
    } else if action.objective_complete && action.active_objective_id.is_some() {
        Some(Cta::Objective)
    } else if action.active_objective_empty && action.active_objective_id.is_some() {
        Some(Cta::AddStep)
    } else if action.all_objectives_done {
        Some(Cta::Finish)
    } else {
        None
    }
}

#[component]
pub fn ActionCard(action: ActionProject, blocking: Option<String>, index: usize) -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let has_backlog = action.has_backlog;
    let workable = action.workable;
    let done_today = action.done_today;
    let urgent = action.urgent && !done_today;
    let all_done = action.all_objectives_done;
    let rank = action.priority_rank;
    let value = action.value();

    let mut classes = vec!["action-card"];
    if workable {
        classes.push("workable");
    }
    if done_today {
        classes.push("done");
    }
    if !workable && has_backlog {
        classes.push("locked");
    }
    if urgent {
        classes.push("urgent");
    }
    if has_backlog && workable && !done_today {
        classes.push("focus-highlight");
    }
    let card_class = classes.join(" ");

    // Tags (escaped inner HTML).
    let mut tags = String::new();
    if let Some(rank) = rank {
        tags.push_str(&format!(
            r#"<span class="badge badge-primary">{} Priorità #{rank}</span>"#,
            icons::svg("crown")
        ));
    } else {
        tags.push_str(r#"<span class="badge badge-muted">Fuori classifica</span>"#);
    }
    tags.push_str(&value_rate_badge_html(
        action.value_economic,
        action.value_opportunity,
        action.value_urgency,
        action.value_effort,
    ));
    if urgent {
        tags.push_str(&format!(
            r#"<span class="badge badge-warning">{} Da riprendere</span>"#,
            icons::svg("clock")
        ));
    }
    if done_today {
        tags.push_str(&format!(
            r#"<span class="badge badge-success">{} Fatto oggi</span>"#,
            icons::svg("checkCircle")
        ));
    }
    if has_backlog && !workable {
        tags.push_str(&format!(
            r#"<span class="badge badge-muted">{} Sblocco in attesa</span>"#,
            icons::svg("lock")
        ));
    }
    if all_done && workable {
        tags.push_str(&format!(
            r#"<span class="badge badge-success">{} Pronto per chiusura</span>"#,
            icons::svg("flag")
        ));
    }

    // Body.
    let mut body = String::new();
    if !has_backlog {
        let hint = if action.objectives_count == 0 {
            "Nessun task registrato. Apri il progetto per definire obiettivi e step: entrerà in classifica e potrà essere lavorato."
        } else {
            "Gli obiettivi non hanno ancora task aperti. Aggiungi degli step per riportare il progetto in classifica."
        };
        body.push_str(&format!(r#"<div class="action-hint">{hint}</div>"#));
    } else if let Some(objective_id) = &action.active_objective_id {
        let _ = objective_id;
        let goal = format::esc(
            action
                .active_objective_goal
                .as_deref()
                .unwrap_or("Senza titolo"),
        );
        let outcome = action
            .active_objective_outcome
            .as_deref()
            .filter(|text| !text.trim().is_empty())
            .map(|text| format!(" · {}", format::esc(text)))
            .unwrap_or_default();
        body.push_str(&format!(
            r#"<div class="action-objective">Obiettivo attivo: <strong>{goal}</strong>{outcome}</div>"#
        ));
        if action.active_objective_empty {
            body.push_str(r#"<div class="action-hint">Questo obiettivo non ha ancora task: aggiungi il primo per iniziare a lavorarci.</div>"#);
        } else if let Some(step) = &action.next_step_text {
            body.push_str(&format!(
                r#"<div class="action-step">{}</div>"#,
                format::esc(step)
            ));
        } else if action.objective_complete {
            body.push_str(r#"<div class="action-hint">Tutti i task di questo obiettivo sono completati: chiudilo per sbloccare il prossimo.</div>"#);
        }
    } else if all_done {
        body.push_str(&format!(
            r#"<div class="action-hint">Tutti gli obiettivi di <strong>{}</strong> sono completati. Archivia il progetto per incassare il valore e i XP.</div>"#,
            format::esc(&action.name)
        ));
    } else {
        body.push_str(r#"<div class="action-hint">Apri il progetto per definire il prossimo obiettivo.</div>"#);
    }

    // Meta.
    let mut meta = String::new();
    if value > 0.0 && rank.is_some() {
        meta.push_str(&format!(
            r#"<span>{} {} valore effettivo</span>"#,
            icons::svg("dollar"),
            format::esc(&format::fmt_money(value, false))
        ));
    }
    match action.days_since {
        None => {
            if has_backlog {
                meta.push_str(&format!(
                    r#"<span>{} Mai lavorato</span>"#,
                    icons::svg("clock")
                ));
            }
        }
        Some(0) => {
            meta.push_str(&format!(
                r#"<span>{} Lavorato oggi</span>"#,
                icons::svg("checkCircle")
            ));
        }
        Some(days) => {
            let label = if days == 1 {
                "ieri".to_string()
            } else {
                format!("{days} giorni fa")
            };
            meta.push_str(&format!(
                r#"<span>{} Ultimo lavoro {label}</span>"#,
                icons::svg("clock")
            ));
        }
    }
    if rank.is_some() {
        let limit_text = if action.daily_task_limit > 0 {
            format!(" / limite {}", action.daily_task_limit)
        } else {
            " · nessun limite".to_string()
        };
        meta.push_str(&format!(
            r#"<span>{} {} task oggi{limit_text}</span>"#,
            icons::svg("list"),
            action.completed_today_count
        ));
    }
    if !workable {
        if let Some(blocking_name) = &blocking {
            meta.push_str(&format!(
                r#"<span>{} Prima: <strong>{}</strong></span>"#,
                icons::svg("lock"),
                format::esc(blocking_name)
            ));
        }
    }

    // Progress.
    let progress_html = if rank.is_some() {
        if action.daily_task_limit > 0 {
            let pct = ((action.completed_today_count as f64 / action.daily_task_limit as f64)
                * 100.0)
                .clamp(0.0, 100.0);
            format!(
                r#"<div class="progress-row"><div class="progress thin"><span class="progress-bar" style="width:{pct:.0}%"></span></div><span class="progress-pct">{}/{}</span></div>"#,
                action.completed_today_count, action.daily_task_limit
            )
        } else if action.completed_today_count > 0 {
            format!(
                r#"<span class="badge badge-muted">{} task oggi</span>"#,
                action.completed_today_count
            )
        } else {
            String::new()
        }
    } else {
        let count = action.objectives_count;
        format!(
            r#"<span class="badge badge-muted">{count} {}</span>"#,
            if count == 1 { "obiettivo" } else { "obiettivi" }
        )
    };

    let cta = cta_for(&action);
    let project_id = action.id.clone();
    let project_name = action.name.clone();
    let value_label = if value > 0.0 {
        format!(" e sbloccherai {}.", format::fmt_money(value, false))
    } else {
        ".".to_string()
    };
    let open_ctx = ctx;
    let open_id = action.id.clone();
    let open_project = move |_| open_ctx.open_project_page(open_id.clone());

    let primary: Option<AnyView> = match cta {
        Some(Cta::Step) => {
            let step_id = action.next_step_id.clone().unwrap_or_default();
            let label = if done_today {
                "Prossimo step"
            } else {
                "Completa step"
            };
            let pid = project_id.clone();
            Some(
                view! {
                    <button
                        type="button"
                        class="btn btn-primary btn-sm"
                        on:click=move |_| actions::complete_step(ctx, pid.clone(), step_id.clone())
                    >
                        <Icon name="check"/>
                        {label}
                        <span class="btn-xp">"+10 XP"</span>
                    </button>
                }
                .into_any(),
            )
        }
        Some(Cta::Objective) => {
            let oid = action.active_objective_id.clone().unwrap_or_default();
            Some(
                view! {
                    <button
                        type="button"
                        class="btn btn-success btn-sm"
                        on:click=move |_| actions::finish_objective(ctx, oid.clone())
                    >
                        <Icon name="flag"/>
                        "Completa obiettivo"
                        <span class="btn-xp">"+50 XP"</span>
                    </button>
                }
                .into_any(),
            )
        }
        Some(Cta::AddStep) => {
            let oid = action.active_objective_id.clone().unwrap_or_default();
            let pid = project_id.clone();
            Some(
                view! {
                    <button
                        type="button"
                        class="btn btn-primary btn-sm"
                        on:click=move |_| {
                            ctx.open_modal(Modal::Step {
                                project_id: pid.clone(),
                                objective_id: oid.clone(),
                                step_id: None,
                            });
                        }
                    >
                        <Icon name="plus"/>
                        "Aggiungi il primo task"
                    </button>
                }
                .into_any(),
            )
        }
        Some(Cta::Finish) => {
            let pid = project_id.clone();
            let name = project_name.clone();
            let value_text = value_label.clone();
            Some(
                view! {
                    <button
                        type="button"
                        class="btn btn-success btn-sm"
                        on:click=move |_| {
                            ctx.confirm(
                                "Archiviare il progetto?",
                                format!(
                                    "\"{name}\" verrà archiviato: incasserai +200 XP{value_text}"
                                ),
                                "Archivia progetto",
                                ConfirmTone::Primary,
                                ConfirmAction::FinishProject(pid.clone()),
                            );
                        }
                    >
                        <Icon name="archive"/>
                        "Archivia progetto"
                        <span class="btn-xp">"+200 XP"</span>
                    </button>
                }
                .into_any(),
            )
        }
        Some(Cta::Limit) => Some(
            view! {
                <button
                    type="button"
                    class="btn btn-secondary btn-sm"
                    disabled
                    title="Hai raggiunto il limite giornaliero per questo progetto"
                >
                    <Icon name="shield"/>
                    "Limite giornaliero raggiunto"
                </button>
            }
            .into_any(),
        ),
        None => None,
    };

    view! {
        <article class=card_class style=format::stagger(index)>
            <div class="action-top">
                <div class="action-left">
                    <span class="action-rank">
                        {rank.map(|rank| format!("#{rank}")).unwrap_or_else(|| "—".to_string())}
                    </span>
                    <div class="action-name">{action.name.clone()}</div>
                    <div class="action-tags" inner_html=tags></div>
                </div>
            </div>
            <div class="action-body" inner_html=body></div>
            <div class="action-meta" inner_html=meta></div>
            <div class="action-foot">
                <div inner_html=progress_html></div>
                <div class="action-actions">
                    {primary}
                    <button type="button" class="btn btn-secondary btn-sm" on:click=open_project>
                        <Icon name="folder"/>
                        "Apri progetto"
                    </button>
                </div>
            </div>
        </article>
    }
}

#[component]
pub fn StatCard(
    tone: &'static str,
    icon_name: &'static str,
    label: &'static str,
    value: String,
    #[prop(optional, into)] unit: String,
    #[prop(optional, into)] meta: String,
) -> impl IntoView {
    view! {
        <div class="stat-card">
            <span class=format!("stat-icon {tone}")><Icon name=icon_name/></span>
            <div class="stat-info">
                <div class="stat-label">{label}</div>
                <div class="stat-value">
                    {value}
                    {(!unit.is_empty()).then(|| view! { <em>{unit}</em> })}
                </div>
                {(!meta.is_empty()).then(|| view! { <div class="stat-meta">{meta}</div> })}
            </div>
        </div>
    }
}

#[component]
pub fn EmptyState(
    icon_name: &'static str,
    title: &'static str,
    text: &'static str,
    children: Children,
) -> impl IntoView {
    view! {
        <div class="empty-state">
            <span class="empty-icon"><Icon name=icon_name/></span>
            <div class="empty-title">{title}</div>
            <div class="empty-text">{text}</div>
            {children()}
        </div>
    }
}

pub fn value_rate_badge_html(
    economic: Option<i32>,
    opportunity: Option<i32>,
    urgency: Option<i32>,
    effort: Option<i32>,
) -> String {
    match value_score(economic, opportunity, urgency, effort) {
        Some(score) => {
            let rate = value_score_dollars(score);
            let title = format!(
                "Valore economico: {}/5 · Opportunità: {}/5 · Urgenza: {}/5 · Sforzo: {}/5 · Score: {:.1}",
                economic.unwrap_or(0),
                opportunity.unwrap_or(0),
                urgency.unwrap_or(0),
                effort.unwrap_or(0),
                score
            );
            format!(
                r#"<span class="badge badge-value" title="{}">{}</span>"#,
                format::esc(&title),
                "$".repeat(rate)
            )
        }
        None => {
            r#"<span class="badge badge-muted" title="Non ancora valutato">Non valutato</span>"#
                .to_string()
        }
    }
}

pub fn value_badge_html(project: &Project) -> String {
    value_rate_badge_html(
        project.value_economic,
        project.value_opportunity,
        project.value_urgency,
        project.value_effort,
    )
}

pub fn skeleton_home() -> AnyView {
    view! {
        <div>
            <div class="sk-grid">
                {(0..4).map(|_| view! { <div class="skeleton sk-stat"></div> }).collect_view()}
            </div>
            <div class="sk-layout">
                <div class="sk-col">
                    <div class="skeleton" style="height:220px;border-radius:26px"></div>
                    <div class="skeleton sk-card"></div>
                    <div class="skeleton sk-card" style="height:110px"></div>
                </div>
                <div class="sk-col">
                    <div class="skeleton sk-card" style="height:230px"></div>
                    <div class="skeleton sk-card" style="height:260px"></div>
                </div>
            </div>
        </div>
    }
    .into_any()
}

pub fn skeleton_projects() -> AnyView {
    view! {
        <div class="project-list">
            {(0..3)
                .map(|_| view! { <div class="skeleton" style="height:118px;border-radius:20px"></div> })
                .collect_view()}
        </div>
    }
    .into_any()
}
