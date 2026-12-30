//! Projects page: ranked by declared dollar value, with objectives and task management.

use std::collections::HashMap;

use crate::actions;
use crate::api::{self, ObjectiveWithSteps, ProjectWithObjectives, Step};
use crate::components::{skeleton_projects, value_badge_html, EmptyState, Icon};
use crate::format;
use crate::icons;
use crate::state::{AppCtx, ConfirmAction, ConfirmTone, Modal, Route, ToastKind};
use leptos::prelude::*;
use leptos::task::spawn_local;

#[derive(Clone, Copy, PartialEq, Eq)]
enum ProjectTab {
    Active,
    Archived,
    All,
}

#[component]
pub fn ProjectsPage() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let tab = RwSignal::new(ProjectTab::Active);
    let query = RwSignal::new(String::new());

    Effect::new(move |_| {
        let _ = ctx.projects_tick.get();
        if ctx.token.get_untracked().is_empty() {
            return;
        }
        spawn_local(async move {
            match api::fetch_projects().await {
                Ok(list) => ctx.projects.set(Some(list)),
                Err(error) => ctx.handle_error(error),
            }
        });
    });

    let new_project = move |_| ctx.open_modal(Modal::Project { project_id: None });

    view! {
        <div class="page-heading">
            <div>
                <h2>"Progetti"</h2>
                <p>"I progetti sono ordinati per valore: prima quelli che valgono di più. A parità di valore contano urgenza, sforzo e ordine manuale."</p>
            </div>
            <div class="page-heading-actions">
                <button type="button" class="btn btn-primary" on:click=new_project>
                    <Icon name="plus"/>
                    "Nuovo progetto"
                </button>
            </div>
        </div>

        {move || match ctx.projects.get() {
            None => skeleton_projects(),
            Some(list) => {
                if list.is_empty() {
                    return view! {
                        <div class="card card-pad">
                            <EmptyState
                                icon_name="folder"
                                title="Ancora nessun progetto"
                                text="Crea il primo progetto e dichiara il suo valore in dollari: Vector lo metterà in classifica e ti dirà da dove iniziare."
                            >
                                <button type="button" class="btn btn-primary" on:click=new_project>
                                    <Icon name="plus"/>
                                    "Nuovo progetto"
                                </button>
                            </EmptyState>
                        </div>
                    }
                    .into_any();
                }

                let active_count = list.iter().filter(|item| !item.project.is_archived()).count();
                let archived_count = list.len() - active_count;
                let mut ranks: HashMap<String, usize> = HashMap::new();
                for (index, item) in list
                    .iter()
                    .filter(|item| !item.project.is_archived())
                    .enumerate()
                {
                    ranks.insert(item.project.id.clone(), index + 1);
                }

                let selected_tab = tab.get();
                let needle = query.get().trim().to_lowercase();
                let filtered: Vec<ProjectWithObjectives> = list
                    .iter()
                    .filter(|item| {
                        let archived = item.project.is_archived();
                        let tab_ok = match selected_tab {
                            ProjectTab::Active => !archived,
                            ProjectTab::Archived => archived,
                            ProjectTab::All => true,
                        };
                        let query_ok = needle.is_empty()
                            || item.project.name.to_lowercase().contains(&needle)
                            || item
                                .project
                                .description
                                .as_deref()
                                .unwrap_or_default()
                                .to_lowercase()
                                .contains(&needle);
                        tab_ok && query_ok
                    })
                    .cloned()
                    .collect();

                let tabs = [
                    (ProjectTab::Active, "Attivi", active_count),
                    (ProjectTab::Archived, "Archiviati", archived_count),
                    (ProjectTab::All, "Tutti", list.len()),
                ]
                .into_iter()
                .map(|(value, label, count)| {
                    view! {
                        <button
                            type="button"
                            role="tab"
                            aria-selected=move || (tab.get() == value).to_string()
                            class=move || {
                                format!(
                                    "segmented-btn{}",
                                    if tab.get() == value { " active" } else { "" }
                                )
                            }
                            on:click=move |_| tab.set(value)
                        >
                            {format!("{label} ({count})")}
                        </button>
                    }
                })
                .collect_view();

                let cards = filtered
                    .iter()
                    .enumerate()
                    .map(|(index, item)| {
                        let rank = ranks.get(&item.project.id).copied();
                        view! { <ProjectCard project=item.clone() rank=rank index=index/> }
                    })
                    .collect_view();

                let body = if filtered.is_empty() {
                    view! {
                        <div class="card card-pad">
                            <EmptyState
                                icon_name="search"
                                title="Nessun progetto trovato"
                                text="Nessun progetto corrisponde ai filtri selezionati. Prova a cambiare scheda o a svuotare la ricerca."
                            >
                                <button
                                    type="button"
                                    class="btn btn-secondary"
                                    on:click=move |_| {
                                        tab.set(ProjectTab::All);
                                        query.set(String::new());
                                    }
                                >
                                    "Azzera filtri"
                                </button>
                            </EmptyState>
                        </div>
                    }
                    .into_any()
                } else {
                    view! { <div class="project-list">{cards}</div> }.into_any()
                };

                view! {
                    <div>
                        <div class="projects-toolbar">
                            <div class="projects-tools-left">
                                <div class="search-box">
                                    <span class="ico" inner_html=icons::svg("search")></span>
                                    <input
                                        class="input"
                                        type="search"
                                        placeholder="Cerca per nome o descrizione…"
                                        aria-label="Cerca progetti"
                                        prop:value=move || query.get()
                                        on:input=move |ev| query.set(event_target_value(&ev))
                                    />
                                </div>
                                <div class="segmented" role="tablist" aria-label="Filtra progetti">
                                    {tabs}
                                </div>
                            </div>
                            <span class="sort-note">
                                <span class="ico" inner_html=icons::svg("dollar")></span>
                                "Ordinati per valore $"
                            </span>
                        </div>
                        {body}
                    </div>
                }
                .into_any()
            }
        }}
    }
}

#[component]
pub fn ArchivedPage() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();

    Effect::new(move |_| {
        let _ = ctx.projects_tick.get();
        if ctx.token.get_untracked().is_empty() {
            return;
        }
        spawn_local(async move {
            match api::fetch_projects().await {
                Ok(list) => ctx.projects.set(Some(list)),
                Err(error) => ctx.handle_error(error),
            }
        });
    });

    view! {
        <div class="page-heading">
            <div>
                <h2>"Archiviati"</h2>
                <p>"Progetti archiviati in sola lettura: qui restano visibili con il loro valore effettivo e i risultati raggiunti."</p>
            </div>
        </div>

        {move || match ctx.projects.get() {
            None => skeleton_projects(),
            Some(list) => {
                let archived: Vec<ProjectWithObjectives> = list
                    .into_iter()
                    .filter(|item| item.project.is_archived())
                    .collect();
                if archived.is_empty() {
                    view! {
                        <div class="card card-pad">
                            <EmptyState
                                icon_name="archive"
                                title="Nessun progetto archiviato"
                                text="Archivia un progetto dalla testata della pagina Progetti: lo ritroverai qui, in sola lettura."
                            >
                                <button
                                    type="button"
                                    class="btn btn-primary"
                                    on:click=move |_| ctx.navigate(Route::Projects)
                                >
                                    <Icon name="folder"/>
                                    "Vai ai progetti"
                                </button>
                            </EmptyState>
                        </div>
                    }
                    .into_any()
                } else {
                    let cards = archived
                        .iter()
                        .enumerate()
                        .map(|(index, item)| {
                            view! { <ProjectCard project=item.clone() rank=None index=index/> }
                        })
                        .collect_view();
                    view! { <div class="project-list">{cards}</div> }.into_any()
                }
            }
        }}
    }
}

#[component]
fn ProjectCard(project: ProjectWithObjectives, rank: Option<usize>, index: usize) -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let project_id = project.project.id.clone();
    let project_name = project.project.name.clone();
    let archived = project.project.is_archived();
    let description = project
        .project
        .description
        .clone()
        .filter(|text| !text.trim().is_empty());
    let (total, done, open, pct) = api::project_stats(&project);
    let objectives = project.objectives.clone();
    let objective_count = objectives.len();

    let mut meta_html = value_badge_html(&project.project);
    let effective_value = project
        .project
        .value_dollars
        .filter(|value| value.is_finite() && *value > 0.0);
    if let Some(value) = effective_value {
        meta_html.push_str(&format!(
            r#"<span class="badge badge-muted">{} Valore effettivo {}</span>"#,
            icons::svg("dollar"),
            format::esc(&format::fmt_money(value, false))
        ));
    }
    if archived {
        meta_html.push_str(&format!(
            r#"<span class="badge badge-muted">{} Archiviato</span>"#,
            icons::svg("archive")
        ));
    }
    meta_html.push_str(&format!(
        r#"<span class="badge badge-muted">{} {objective_count} {}</span>"#,
        icons::svg("target"),
        if objective_count == 1 {
            "obiettivo"
        } else {
            "obiettivi"
        }
    ));
    if total > 0 {
        meta_html.push_str(&format!(
            r#"<span class="badge badge-muted">{} {done}/{total} task</span>"#,
            icons::svg("list")
        ));
    } else if !archived {
        meta_html.push_str(&format!(
            r#"<span class="badge badge-warning">{} Nessun task</span>"#,
            icons::svg("alert")
        ));
    }
    if let Some(urgency) = project.project.value_urgency {
        meta_html.push_str(&format!(
            r#"<span class="badge badge-muted">Urgenza {urgency}/5</span>"#
        ));
    }
    if let Some(effort) = project.project.value_effort {
        meta_html.push_str(&format!(
            r#"<span class="badge badge-muted">Sforzo {effort}/5</span>"#
        ));
    }
    if open > 0 && !archived {
        meta_html.push_str(&format!(
            r#"<span class="badge badge-primary">{} In corso</span>"#,
            icons::svg("activity")
        ));
    }

    let progress_view = (total > 0).then(|| {
        let bar_class = if pct >= 100 {
            "progress emerald"
        } else {
            "progress"
        };
        view! {
            <div class="project-progress">
                <div class=bar_class>
                    <span class="progress-bar" style=format!("width:{pct}%")></span>
                </div>
                <span>{format!("{done}/{total} · {pct}%")}</span>
            </div>
        }
    });

    let id_open = project_id.clone();
    let is_open = move || ctx.open_project.get().as_deref() == Some(id_open.as_str());

    let head_click = {
        let id = project_id.clone();
        move |_| {
            if ctx.open_project.get_untracked().as_deref() == Some(id.as_str()) {
                ctx.open_project.set(None);
            } else {
                ctx.open_project.set(Some(id.clone()));
            }
        }
    };

    let edit_click = {
        let id = project_id.clone();
        move |ev: leptos::ev::MouseEvent| {
            ev.stop_propagation();
            ctx.open_modal(Modal::Project {
                project_id: Some(id.clone()),
            });
        }
    };

    let read_only = archived;
    let rank_view = match rank {
        Some(rank) => view! {
            <span class="project-rank">
                <small>"Rank"</small>
                {rank}
            </span>
        }
        .into_any(),
        None => view! {
            <span class="project-rank">
                <span class="ico" inner_html=icons::svg("archive")></span>
            </span>
        }
        .into_any(),
    };

    let archived_value = api::project_value(&project.project);
    let archive_click = {
        let id = project_id.clone();
        let name = project_name.clone();
        let value = archived_value;
        move |ev: leptos::ev::MouseEvent| {
            ev.stop_propagation();
            let value_text = if value > 0.0 {
                format!(" e sbloccherai {}.", format::fmt_money(value, false))
            } else {
                ".".to_string()
            };
            ctx.confirm(
                "Archiviare il progetto?",
                format!(
                    "\"{name}\" verrà archiviato e spostato in Archiviati: incasserai +200 XP{value_text}"
                ),
                "Archivia progetto",
                ConfirmTone::Primary,
                ConfirmAction::FinishProject(id.clone()),
            );
        }
    };

    view! {
        <article
            class=move || {
                let mut classes = vec!["project-card"];
                if archived {
                    classes.push("archived");
                }
                if is_open() {
                    classes.push("open");
                }
                classes.join(" ")
            }
            style=format::stagger(index)
        >
            <div class="project-head" on:click=head_click>
                {rank_view}
                <div class="project-main">
                    <div class="project-title-row">
                        <span class="project-title">{project_name.clone()}</span>
                    </div>
                    {description.map(|text| view! { <div class="project-desc">{text}</div> })}
                    <div class="project-meta" inner_html=meta_html></div>
                    {progress_view}
                </div>
                <div class="project-head-right">
                    {(!archived).then(|| view! {
                        <button
                            type="button"
                            class="icon-btn"
                            title="Archivia progetto e sposta in Archiviati"
                            aria-label="Archivia progetto"
                            on:click=archive_click
                        >
                            <Icon name="archive"/>
                        </button>
                        <button
                            type="button"
                            class="icon-btn"
                            title="Modifica progetto"
                            aria-label="Modifica progetto"
                            on:click=edit_click
                        >
                            <Icon name="edit"/>
                        </button>
                    })}
                    <span class="project-chevron" aria-hidden="true">
                        <Icon name="chevronDown"/>
                    </span>
                </div>
            </div>
            <Show when=is_open.clone()>
                <ProjectBody
                    project_id=project_id.clone()
                    objectives=objectives.clone()
                    read_only=read_only
                    value=archived_value
                />
            </Show>
        </article>
    }
}

#[component]
fn ProjectBody(
    project_id: String,
    objectives: Vec<ObjectiveWithSteps>,
    read_only: bool,
    value: f64,
) -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let order_ids: Vec<String> = objectives
        .iter()
        .map(|objective| objective.objective.id.clone())
        .collect();
    let objectives_meta: Vec<(String, String)> = objectives
        .iter()
        .map(|objective| {
            (
                objective.objective.id.clone(),
                objective.objective.goal.clone(),
            )
        })
        .collect();

    let add_objective = {
        let id = project_id.clone();
        move |_: leptos::ev::MouseEvent| {
            ctx.open_modal(Modal::Objective {
                project_id: id.clone(),
                objective_id: None,
            });
        }
    };

    let objectives_view = if objectives.is_empty() {
        let add_button = (!read_only).then(|| {
            let add_objective = add_objective.clone();
            view! {
                <button type="button" class="btn btn-primary" on:click=add_objective>
                    <Icon name="plus"/>
                    "Aggiungi obiettivo"
                </button>
            }
        });
        view! {
            <div class="empty-state">
                <span class="empty-icon" inner_html=icons::svg("target")></span>
                <div class="empty-title">"Nessun obiettivo"</div>
                <div class="empty-text">
                    "Definisci il primo obiettivo di questo progetto e aggiungi i task: il progetto entrerà in classifica e diventerà lavorabile."
                </div>
                {add_button}
            </div>
        }
        .into_any()
    } else {
        let cards = objectives
            .iter()
            .enumerate()
            .map(|(objective_index, objective)| {
                view! {
                    <ObjectiveCard
                        project_id=project_id.clone()
                        objective=objective.clone()
                        index=objective_index
                        order_ids=order_ids.clone()
                        objectives_meta=objectives_meta.clone()
                        read_only=read_only
                    />
                }
            })
            .collect_view();
        view! { <div class="obj-list">{cards}</div> }.into_any()
    };

    let body_actions = (!read_only).then(|| {
        let add_objective = add_objective.clone();
        view! {
            <div class="project-body-actions">
                <div class="roadmap-title">
                    <span class="ico" inner_html=icons::svg("flag")></span>
                    "Obiettivi e task"
                </div>
                <div class="action-actions">
                    <button type="button" class="btn btn-secondary btn-sm" on:click=add_objective>
                        <Icon name="plus"/>
                        "Aggiungi obiettivo"
                    </button>
                </div>
            </div>
        }
    });

    let add_objective_footer = {
        let id = project_id.clone();
        move |_: leptos::ev::MouseEvent| {
            ctx.open_modal(Modal::Objective {
                project_id: id.clone(),
                objective_id: None,
            });
        }
    };

    let read_only_note = read_only.then(|| {
        view! {
            <div class="project-body-actions">
                <div class="roadmap-title">
                    <span class="ico" inner_html=icons::svg("lock")></span>
                    "Progetto archiviato · sola lettura"
                </div>
                <span class="badge badge-success">Incassato {format::fmt_money(value, false)}</span>
            </div>
        }
    });

    view! {
        <div class="project-body">
            {read_only_note}
            {body_actions}
            {objectives_view}
            {(!read_only && !objectives.is_empty()).then(|| view! {
                <button type="button" class="add-objective-btn" on:click=add_objective_footer>
                    <Icon name="plus"/>
                    "Aggiungi obiettivo"
                </button>
            })}
        </div>
    }
}

#[component]
fn ObjectiveCard(
    project_id: String,
    objective: ObjectiveWithSteps,
    index: usize,
    order_ids: Vec<String>,
    objectives_meta: Vec<(String, String)>,
    read_only: bool,
) -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let objective_id = objective.objective.id.clone();
    let goal = objective.objective.goal.clone();
    let outcome = (!objective.objective.outcome.trim().is_empty())
        .then(|| objective.objective.outcome.clone());
    let active = objective.active;
    let completed = objective.objective.completed;
    let steps = objective.steps.clone();
    let open_steps = objective.open_steps();
    let done_steps = objective.done_steps();
    let total_steps = steps.len();
    let has_steps = !steps.is_empty();

    let objective_class = {
        let mut classes = vec!["obj-card"];
        if active {
            classes.push("active");
        }
        if completed {
            classes.push("completed");
        }
        classes.join(" ")
    };

    let mut tags_html = String::new();
    if active {
        tags_html.push_str(&format!(
            r#"<span class="badge badge-primary">{} Attivo</span>"#,
            icons::svg("zap")
        ));
    }
    if completed {
        tags_html.push_str(&format!(
            r#"<span class="badge badge-success">{} Completato</span>"#,
            icons::svg("checkCircle")
        ));
    } else if open_steps == 0 && has_steps {
        tags_html.push_str(&format!(
            r#"<span class="badge badge-success">{} Pronto da chiudere</span>"#,
            icons::svg("flag")
        ));
    }
    if total_steps > 0 {
        tags_html.push_str(&format!(
            r#"<span class="badge badge-muted">{} {}/{} task</span>"#,
            icons::svg("list"),
            done_steps,
            total_steps
        ));
    } else if !completed {
        tags_html.push_str(&format!(
            r#"<span class="badge badge-muted">{} Nessun task</span>"#,
            icons::svg("list")
        ));
    }

    // Reorder handlers.
    let move_up = {
        let project_id = project_id.clone();
        let order_ids = order_ids.clone();
        move |_: leptos::ev::MouseEvent| {
            if index == 0 || read_only {
                return;
            }
            let mut order = order_ids.clone();
            order.swap(index, index - 1);
            let project_id = project_id.clone();
            spawn_local(async move {
                match api::reorder_objectives(&project_id, order).await {
                    Ok(()) => {
                        ctx.reload_projects();
                        ctx.refresh_home();
                    }
                    Err(error) => ctx.handle_error(error),
                }
            });
        }
    };
    let move_down_project_id = project_id.clone();
    let move_down_order_ids = order_ids.clone();

    let edit_objective = {
        let project_id = project_id.clone();
        let objective_id = objective_id.clone();
        move |_| {
            ctx.open_modal(Modal::Objective {
                project_id: project_id.clone(),
                objective_id: Some(objective_id.clone()),
            });
        }
    };
    let finish_objective_id = objective_id.clone();
    let delete_objective = {
        let objective_id = objective_id.clone();
        let goal = goal.clone();
        let blocked = has_steps;
        move |_| {
            if blocked {
                ctx.toast(
                    "Sposta o cancella prima i task di questo obiettivo.",
                    ToastKind::Info,
                );
                return;
            }
            ctx.confirm(
                "Eliminare l'obiettivo?",
                format!("\"{goal}\" verrà eliminato definitivamente."),
                "Elimina obiettivo",
                ConfirmTone::Danger,
                ConfirmAction::DeleteObjective(objective_id.clone()),
            );
        }
    };

    let bulk_steps = {
        let project_id = project_id.clone();
        let objective_id = objective_id.clone();
        move |_| {
            ctx.open_modal(Modal::BulkSteps {
                project_id: project_id.clone(),
                objective_id: objective_id.clone(),
            });
        }
    };

    // Inline add-step form.
    let step_text = RwSignal::new(String::new());
    let step_adding = RwSignal::new(false);
    let add_step_submit = {
        let project_id = project_id.clone();
        let objective_id = objective_id.clone();
        move |ev: leptos::ev::SubmitEvent| {
            ev.prevent_default();
            if step_adding.get_untracked() {
                return;
            }
            let text = step_text.get_untracked().trim().to_string();
            if text.is_empty() {
                return;
            }
            step_adding.set(true);
            let project_id = project_id.clone();
            let objective_id = objective_id.clone();
            spawn_local(async move {
                let result = api::add_step(&project_id, &objective_id, &text).await;
                step_adding.set(false);
                match result {
                    Ok(_) => {
                        step_text.set(String::new());
                        ctx.toast("Task aggiunto.", ToastKind::Success);
                        ctx.reload_projects();
                        ctx.refresh_home();
                    }
                    Err(error) => ctx.handle_error(error),
                }
            });
        }
    };

    let step_rows = steps
        .iter()
        .map(|step| view! { <StepRow step=step.clone() project_id=project_id.clone() objectives_meta=objectives_meta.clone() read_only=read_only/> })
        .collect_view();

    let add_step_form = (!read_only).then(|| {
        view! {
            <form class="add-step-form" on:submit=add_step_submit>
                <input
                    class="input"
                    type="text"
                    placeholder="Aggiungi un task e premi Invio…"
                    aria-label="Nuovo task"
                    prop:value=move || step_text.get()
                    on:input=move |ev| step_text.set(event_target_value(&ev))
                />
                <button
                    type="submit"
                    class="btn btn-primary btn-sm"
                    disabled=move || step_adding.get()
                >
                    {move || if step_adding.get() {
                        view! { <span class="ico spin" inner_html=icons::svg("refresh")></span> }.into_any()
                    } else {
                        view! { <Icon name="plus"/> }.into_any()
                    }}
                    "Aggiungi"
                </button>
            </form>
        }
    });

    let footer = (!read_only).then(|| {
        view! {
            <div class="obj-foot">
                <button type="button" class="btn btn-ghost btn-xs" on:click=bulk_steps>
                    <Icon name="list"/>
                    "Aggiungi più task"
                </button>
            </div>
        }
    });

    view! {
        <div class=objective_class>
            <div class="obj-head">
                <span class="obj-priority">
                    {if completed {
                        view! { <Icon name="check"/> }.into_any()
                    } else {
                        view! { {(index + 1).to_string()} }.into_any()
                    }}
                </span>
                <div class="obj-info">
                    <div class="obj-goal">{goal}</div>
                    {outcome.map(|text| view! {
                        <div class="obj-outcome"><strong>"Risultato atteso: "</strong>{text}</div>
                    })}
                    <div class="obj-tags" inner_html=tags_html></div>
                </div>
                {(!read_only).then(|| view! {
                    <div class="obj-actions">
                        <button
                            type="button"
                            class="btn btn-icon btn-xs btn-ghost"
                            title="Sposta su"
                            aria-label="Sposta obiettivo su"
                            disabled=index == 0
                            on:click=move_up
                        >
                            <Icon name="chevronUp"/>
                        </button>
                        <button
                            type="button"
                            class="btn btn-icon btn-xs btn-ghost"
                            title="Sposta giù"
                            aria-label="Sposta obiettivo giù"
                            disabled={index + 1 >= order_ids.len()}
                            on:click=move |_: leptos::ev::MouseEvent| {
                                if index + 1 < move_down_order_ids.len() && !read_only {
                                    let mut order = move_down_order_ids.clone();
                                    order.swap(index, index + 1);
                                    let project_id = move_down_project_id.clone();
                                    spawn_local(async move {
                                        match api::reorder_objectives(&project_id, order).await {
                                            Ok(()) => {
                                                ctx.reload_projects();
                                                ctx.refresh_home();
                                            }
                                            Err(error) => ctx.handle_error(error),
                                        }
                                    });
                                }
                            }
                        >
                            <Icon name="chevronDown"/>
                        </button>
                        {(!completed).then(|| view! {
                            <button
                                type="button"
                                class="btn btn-icon btn-xs btn-success"
                                title=if open_steps == 0 {
                                    "Completa obiettivo (+50 XP)".to_string()
                                } else {
                                    format!("Completa prima i {open_steps} task aperti")
                                }
                                aria-label="Completa obiettivo"
                                disabled={open_steps > 0}
                                on:click=move |_: leptos::ev::MouseEvent| {
                                    actions::finish_objective(ctx, finish_objective_id.clone())
                                }
                            >
                                <Icon name="flag"/>
                            </button>
                        })}
                        <button
                            type="button"
                            class="btn btn-icon btn-xs btn-ghost"
                            title="Modifica obiettivo"
                            aria-label="Modifica obiettivo"
                            on:click=edit_objective
                        >
                            <Icon name="edit"/>
                        </button>
                        <button
                            type="button"
                            class="btn btn-icon btn-xs btn-ghost"
                            title=if has_steps {
                                "Sposta o cancella prima i task".to_string()
                            } else {
                                "Elimina obiettivo".to_string()
                            }
                            aria-label="Elimina obiettivo"
                            on:click=delete_objective
                        >
                            <Icon name="trash"/>
                        </button>
                    </div>
                })}
            </div>
            <div class="obj-steps">
                {(!has_steps).then(|| view! {
                    <div class="step-empty">
                        "Nessun task. Aggiungi il primo step qui sotto."
                    </div>
                })}
                {step_rows}
                {add_step_form}
            </div>
            {footer}
        </div>
    }
}

#[component]
fn StepRow(
    step: Step,
    project_id: String,
    objectives_meta: Vec<(String, String)>,
    read_only: bool,
) -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let step_id = step.id.clone();
    let done = step.done;
    let text = step.text.clone();

    let toggle = {
        let step_id = step_id.clone();
        move |_| actions::toggle_step(ctx, step_id.clone())
    };
    let edit = {
        let step_id = step_id.clone();
        let project_id = project_id.clone();
        let objective_id = step.objective_id.clone().unwrap_or_default();
        move |ev: leptos::ev::MouseEvent| {
            ev.stop_propagation();
            ctx.open_modal(Modal::Step {
                project_id: project_id.clone(),
                objective_id: objective_id.clone(),
                step_id: Some(step_id.clone()),
            });
        }
    };
    let move_step = {
        let step_id = step_id.clone();
        let project_id = project_id.clone();
        let current = step.objective_id.clone().unwrap_or_default();
        let objectives_meta = objectives_meta.clone();
        move |ev: leptos::ev::MouseEvent| {
            ev.stop_propagation();
            ctx.open_modal(Modal::MoveStep {
                step_id: step_id.clone(),
                project_id: project_id.clone(),
                current_objective_id: current.clone(),
                objectives: objectives_meta.clone(),
            });
        }
    };
    let delete = {
        let step_id = step_id.clone();
        let text = text.clone();
        move |ev: leptos::ev::MouseEvent| {
            ev.stop_propagation();
            ctx.confirm(
                "Eliminare il task?",
                format!("\"{text}\" verrà eliminato definitivamente."),
                "Elimina task",
                ConfirmTone::Danger,
                ConfirmAction::DeleteStep(step_id.clone()),
            );
        }
    };

    let check = if read_only {
        view! {
            <span class="step-check" aria-hidden="true">
                <Icon name="check"/>
            </span>
        }
        .into_any()
    } else {
        view! {
            <button
                type="button"
                class="step-check"
                aria-pressed=done.to_string()
                aria-label=if done { "Segna come da fare" } else { "Segna come completato" }
                on:click=toggle
            >
                <Icon name="check"/>
            </button>
        }
        .into_any()
    };

    view! {
        <div class=format!("step-row{}", if done { " done" } else { "" })>
            {check}
            <span class="step-text">{text}</span>
            {(!read_only).then(|| view! {
                <div class="step-actions">
                    <button
                        type="button"
                        class="btn btn-icon btn-xs btn-ghost"
                        title="Modifica task"
                        aria-label="Modifica task"
                        on:click=edit
                    >
                        <Icon name="edit"/>
                    </button>
                    {(objectives_meta.len() > 1).then(|| view! {
                        <button
                            type="button"
                            class="btn btn-icon btn-xs btn-ghost"
                            title="Sposta in un altro obiettivo"
                            aria-label="Sposta task"
                            on:click=move_step
                        >
                            <Icon name="move"/>
                        </button>
                    })}
                    <button
                        type="button"
                        class="btn btn-icon btn-xs btn-ghost"
                        title="Elimina task"
                        aria-label="Elimina task"
                        on:click=delete
                    >
                        <Icon name="trash"/>
                    </button>
                </div>
            })}
        </div>
    }
}
