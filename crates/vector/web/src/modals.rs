//! Global modal host and all application dialogs.

use crate::actions;
use crate::api::{self, Project};
use crate::components::Icon;
use crate::format;
use crate::icons;
use crate::state::{AppCtx, ConfirmAction, ConfirmTone, Modal, ToastKind};
use leptos::prelude::*;
use leptos::task::spawn_local;
use serde_json::json;

#[component]
fn ModalFrame(
    #[prop(into)] title: String,
    #[prop(optional, into)] sub: String,
    #[prop(optional, into)] size: String,
    children: Children,
) -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let close_backdrop = move |_| ctx.close_modal();
    let close_button = move |_| ctx.close_modal();
    let modal_class = if size.is_empty() {
        "modal".to_string()
    } else {
        format!("modal {size}")
    };
    let aria_label = title.clone();
    view! {
        <div class="modal-backdrop" role="presentation" on:click=close_backdrop>
            <div
                class=modal_class
                role="dialog"
                aria-modal="true"
                aria-label=aria_label
                on:click=|ev| ev.stop_propagation()
            >
                <div class="modal-head">
                    <div>
                        <div class="modal-title">{title.clone()}</div>
                        {(!sub.is_empty()).then(|| view! { <div class="modal-sub">{sub.clone()}</div> })}
                    </div>
                    <button
                        type="button"
                        class="modal-close"
                        aria-label="Chiudi"
                        on:click=close_button
                    >
                        <Icon name="x"/>
                    </button>
                </div>
                {children()}
            </div>
        </div>
    }
}

#[component]
fn FormError(error: RwSignal<Option<String>>) -> impl IntoView {
    view! {
        <div
            class=move || {
                format!(
                    "form-error{}",
                    if error.get().is_some() { " show" } else { "" }
                )
            }
            role="alert"
        >
            <span class="ico" inner_html=icons::svg("alert")></span>
            <span>{move || error.get().unwrap_or_default()}</span>
        </div>
    }
}

#[component]
fn SubmitButton(
    pending: RwSignal<bool>,
    #[prop(into)] label: String,
    #[prop(optional, into)] loading_label: String,
    #[prop(optional)] icon_name: Option<&'static str>,
) -> impl IntoView {
    let icon = icon_name.unwrap_or("save");
    let loading = if loading_label.is_empty() {
        "Salvataggio…".to_string()
    } else {
        loading_label
    };
    view! {
        <button type="submit" class="btn btn-primary" disabled=move || pending.get()>
            {move || {
                if pending.get() {
                    view! {
                        <span class="ico spin" inner_html=icons::svg("refresh")></span>
                        {loading.clone()}
                    }
                    .into_any()
                } else {
                    view! {
                        <Icon name=icon/>
                        {label.clone()}
                    }
                    .into_any()
                }
            }}
        </button>
    }
}

#[component]
fn ScorePicker(label: &'static str, hint: &'static str, value: RwSignal<i32>) -> impl IntoView {
    view! {
        <div class="field">
            <span class="label">{label}</span>
            <div class="score-picker">
                {(1..=5)
                    .map(|score| {
                        view! {
                            <button
                                type="button"
                                class=move || {
                                    format!(
                                        "score-btn{}",
                                        if value.get() == score { " active" } else { "" }
                                    )
                                }
                                aria-pressed=move || (value.get() == score).to_string()
                                on:click=move |_| value.set(score)
                            >
                                {score}
                            </button>
                        }
                    })
                    .collect_view()}
            </div>
            <span class="hint">{hint}</span>
        </div>
    }
}

fn fail(ctx: AppCtx, error: api::ApiError, error_signal: RwSignal<Option<String>>) {
    if error.status == 401 {
        ctx.expire_session();
    } else {
        error_signal.set(Some(error.message));
    }
}

#[component]
fn ConfirmModal(
    title: String,
    message: String,
    confirm_label: String,
    tone: ConfirmTone,
    action: ConfirmAction,
) -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let (badge_class, icon_name, btn_class) = match tone {
        ConfirmTone::Danger => ("modal-icon-badge danger", "alert", "btn btn-danger"),
        ConfirmTone::Primary => ("modal-icon-badge success", "checkCircle", "btn btn-primary"),
    };
    let confirm = move |_| {
        let pending_action = action.clone();
        ctx.close_modal();
        actions::execute_confirm(ctx, pending_action);
    };
    view! {
        <ModalFrame title=title size="modal-sm">
            <div class="modal-body">
                <span class=badge_class inner_html=icons::svg(icon_name)></span>
                <div style="font-size:13.5px;color:var(--text-soft);line-height:1.55">
                    {message}
                </div>
            </div>
            <div class="modal-foot">
                <button
                    type="button"
                    class="btn btn-secondary"
                    on:click=move |_| ctx.close_modal()
                >
                    "Annulla"
                </button>
                <button type="button" class=btn_class on:click=confirm>
                    {confirm_label}
                </button>
            </div>
        </ModalFrame>
    }
}

#[component]
fn ProjectModal(project_id: Option<String>) -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let list_from_ctx = ctx.projects.get_untracked().map(|list| {
        list.into_iter()
            .map(|item| item.project)
            .collect::<Vec<_>>()
    });
    let existing = project_id.as_ref().and_then(|id| {
        list_from_ctx
            .as_ref()
            .and_then(|list| list.iter().find(|project| &project.id == id).cloned())
    });
    let projects = RwSignal::new(list_from_ctx.unwrap_or_default());
    let name = RwSignal::new(
        existing
            .as_ref()
            .map(|project| project.name.clone())
            .unwrap_or_default(),
    );
    let description = RwSignal::new(
        existing
            .as_ref()
            .and_then(|project| project.description.clone())
            .unwrap_or_default(),
    );
    let value_raw = RwSignal::new(
        existing
            .as_ref()
            .and_then(|project| project.value_dollars)
            .map(format::plain_money)
            .unwrap_or_default(),
    );
    let economic = RwSignal::new(
        existing
            .as_ref()
            .and_then(|project| project.value_economic)
            .unwrap_or(3)
            .clamp(1, 5),
    );
    let opportunity = RwSignal::new(
        existing
            .as_ref()
            .and_then(|project| project.value_opportunity)
            .unwrap_or(3)
            .clamp(1, 5),
    );
    let urgency = RwSignal::new(
        existing
            .as_ref()
            .and_then(|project| project.value_urgency)
            .unwrap_or(3)
            .clamp(1, 5),
    );
    let effort = RwSignal::new(
        existing
            .as_ref()
            .and_then(|project| project.value_effort)
            .unwrap_or(3)
            .clamp(1, 5),
    );
    let pending = RwSignal::new(false);
    let error = RwSignal::new(None::<String>);

    if existing.is_none() || projects.get_untracked().is_empty() {
        let edit_id = project_id.clone();
        spawn_local(async move {
            match api::fetch_projects().await {
                Ok(items) => {
                    let all: Vec<Project> = items.into_iter().map(|item| item.project).collect();
                    projects.set(all.clone());
                    if let Some(project) = edit_id
                        .as_ref()
                        .and_then(|id| all.iter().find(|project| &project.id == id))
                    {
                        name.set(project.name.clone());
                        description.set(project.description.clone().unwrap_or_default());
                        value_raw.set(
                            project
                                .value_dollars
                                .map(format::plain_money)
                                .unwrap_or_default(),
                        );
                        economic.set(project.value_economic.unwrap_or(3).clamp(1, 5));
                        opportunity.set(project.value_opportunity.unwrap_or(3).clamp(1, 5));
                        urgency.set(project.value_urgency.unwrap_or(3).clamp(1, 5));
                        effort.set(project.value_effort.unwrap_or(3).clamp(1, 5));
                    }
                }
                Err(err) => ctx.handle_error(err),
            }
        });
    }

    let is_edit = project_id.is_some();
    let title = if is_edit {
        "Modifica progetto"
    } else {
        "Nuovo progetto"
    };
    let sub = if is_edit {
        "Aggiorna valore effettivo e parametri: la classifica si ricalcola subito."
    } else {
        "Dichiara valore effettivo e parametri: entrerà subito in classifica."
    };
    let edit_id_rank = project_id.clone();
    let edit_id_submit = project_id.clone();

    let on_submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        if pending.get_untracked() {
            return;
        }
        let trimmed_name = name.get_untracked().trim().to_string();
        if trimmed_name.is_empty() {
            error.set(Some("Nome progetto mancante.".to_string()));
            return;
        }
        let raw_value = value_raw.get_untracked();
        let value = if raw_value.trim().is_empty() {
            None
        } else {
            match format::parse_dollar(&raw_value) {
                Some(parsed) => Some(parsed),
                None => {
                    error.set(Some("Valore del progetto non valido.".to_string()));
                    return;
                }
            }
        };
        error.set(None);
        pending.set(true);
        let payload = json!({
            "name": trimmed_name,
            "description": description.get_untracked().trim().to_string(),
            "valueDollars": value,
            "valueEconomic": economic.get_untracked(),
            "valueOpportunity": opportunity.get_untracked(),
            "valueUrgency": urgency.get_untracked(),
            "valueEffort": effort.get_untracked(),
        });
        let edit_id = edit_id_submit.clone();
        spawn_local(async move {
            let result = match &edit_id {
                Some(id) => api::edit_project(id, payload).await,
                None => api::add_project(payload).await,
            };
            pending.set(false);
            match result {
                Ok(_) => {
                    ctx.close_modal();
                    ctx.toast(
                        if edit_id.is_some() {
                            "Progetto aggiornato."
                        } else {
                            "Progetto creato."
                        },
                        ToastKind::Success,
                    );
                    ctx.refresh_home();
                    ctx.reload_projects();
                    ctx.reload_habits();
                }
                Err(err) => fail(ctx, err, error),
            }
        });
    };

    view! {
        <ModalFrame title=title sub=sub size="modal-lg">
            <form class="modal-form" on:submit=on_submit>
                <div class="modal-body">
                    <div class="field">
                        <label class="label" for="project-name">
                            "Nome progetto "
                            <span class="req">"*"</span>
                        </label>
                        <input
                            id="project-name"
                            class="input"
                            type="text"
                            placeholder="Es. Lancio nuova offerta"
                            prop:value=move || name.get()
                            on:input=move |ev| name.set(event_target_value(&ev))
                        />
                    </div>

                    <div class="field">
                        <label class="label" for="project-value">
                            "Valore effettivo (USD)"
                        </label>
                        <input
                            id="project-value"
                            class="input mono"
                            type="text"
                            placeholder="$ 5.000"
                            prop:value=move || value_raw.get()
                            on:input=move |ev| value_raw.set(event_target_value(&ev))
                        />
                        <span class="hint">
                            "Quanto vale davvero per te questo progetto, espresso in dollari. Può essere anche vuoto. I progetti con valore più alto vanno fatti prima."
                        </span>
                    </div>

                    <div class="value-preview">
                        <span>"Valore Effettivo"</span>
                        <strong>
                            {move || {
                                let raw = value_raw.get();
                                if raw.trim().is_empty() {
                                    "—".to_string()
                                } else {
                                    format::parse_dollar(&raw)
                                        .map(|value| format::fmt_money(value, false))
                                        .unwrap_or_else(|| "—".to_string())
                                }
                            }}
                        </strong>
                    </div>
                    <div class="value-preview">
                        <span>"Valore economico"</span>
                        <strong>
                            {move || {
                                let scores = (
                                    Some(economic.get()),
                                    Some(opportunity.get()),
                                    Some(urgency.get()),
                                    Some(effort.get()),
                                );
                                match api::value_score(scores.0, scores.1, scores.2, scores.3) {
                                    Some(score) => format!(
                                        "{} · score {:.1}",
                                        "$".repeat(api::value_score_dollars(score)),
                                        score
                                    ),
                                    None => "—".to_string(),
                                }
                            }}
                        </strong>
                    </div>
                    <div class="value-preview">
                        <span>"Posizione stimata in classifica"</span>
                        <span class="rank-preview">
                            {move || {
                                let raw = value_raw.get();
                                let value = if raw.trim().is_empty() {
                                    None
                                } else {
                                    format::parse_dollar(&raw)
                                };
                                let draft = Project {
                                    id: "__draft__".to_string(),
                                    name: name.get(),
                                    value_dollars: value,
                                    value_economic: Some(economic.get()),
                                    value_opportunity: Some(opportunity.get()),
                                    value_urgency: Some(urgency.get()),
                                    value_effort: Some(effort.get()),
                                    ..Default::default()
                                };
                                let list = projects.get();
                                let rank = api::estimate_rank(
                                    &list,
                                    edit_id_rank.as_deref(),
                                    &draft,
                                );
                                if rank == 1 {
                                    "#1 · diventerà il progetto più importante".to_string()
                                } else {
                                    format!("#{rank} tra i progetti attivi")
                                }
                            }}
                        </span>
                    </div>

                    <div class="field">
                        <label class="label" for="project-description">"Descrizione"</label>
                        <textarea
                            id="project-description"
                            class="textarea"
                            style="min-height:74px"
                            placeholder="Note brevi su obiettivo, contesto o prossimi passi…"
                            prop:value=move || description.get()
                            on:input=move |ev| description.set(event_target_value(&ev))
                        ></textarea>
                    </div>

                    <div class="form-grid two">
                        <ScorePicker
                            label="Valore economico"
                            hint="1 = nessun impatto economico · 5 = impatto diretto e rilevante"
                            value=economic
                        />
                        <ScorePicker
                            label="Opportunità"
                            hint="1 = nessuna nuova opportunità · 5 = apre opportunità significative"
                            value=opportunity
                        />
                        <ScorePicker
                            label="Urgenza"
                            hint="1 = nessuna scadenza · 5 = urgente/bloccante ora"
                            value=urgency
                        />
                        <ScorePicker
                            label="Sforzo"
                            hint="1 = poche ore · 5 = mesi di lavoro"
                            value=effort
                        />
                    </div>

                    <FormError error=error/>
                </div>
                <div class="modal-foot">
                    <button
                        type="button"
                        class="btn btn-secondary"
                        on:click=move |_| ctx.close_modal()
                    >
                        "Annulla"
                    </button>
                    <SubmitButton
                        pending=pending
                        label=if is_edit { "Salva modifiche" } else { "Crea progetto" }
                        loading_label="Salvataggio…"
                        icon_name=if is_edit { "save" } else { "plus" }
                    />
                </div>
            </form>
        </ModalFrame>
    }
}

#[component]
fn ObjectiveModal(project_id: String, objective_id: Option<String>) -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let existing = objective_id.as_ref().and_then(|id| {
        ctx.projects.get_untracked().and_then(|list| {
            list.into_iter()
                .flat_map(|project| project.objectives)
                .find(|objective| &objective.objective.id == id)
                .map(|objective| objective.objective)
        })
    });
    let goal = RwSignal::new(
        existing
            .as_ref()
            .map(|objective| objective.goal.clone())
            .unwrap_or_default(),
    );
    let outcome = RwSignal::new(
        existing
            .as_ref()
            .map(|objective| objective.outcome.clone())
            .unwrap_or_default(),
    );
    let pending = RwSignal::new(false);
    let error = RwSignal::new(None::<String>);
    let is_edit = objective_id.is_some();
    let title = if is_edit {
        "Modifica obiettivo"
    } else {
        "Nuovo obiettivo"
    };
    let sub = if is_edit {
        "Aggiorna obiettivo e risultato atteso."
    } else {
        "Verrà messo in coda, dopo gli obiettivi già pianificati per questo progetto."
    };
    let objective_id_submit = objective_id.clone();

    let on_submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        if pending.get_untracked() {
            return;
        }
        let trimmed_goal = goal.get_untracked().trim().to_string();
        if trimmed_goal.is_empty() {
            error.set(Some("Obiettivo mancante.".to_string()));
            return;
        }
        let trimmed_outcome = outcome.get_untracked().trim().to_string();
        error.set(None);
        pending.set(true);
        let project_id = project_id.clone();
        let edit_id = objective_id_submit.clone();
        spawn_local(async move {
            let result = match &edit_id {
                Some(id) => api::edit_objective(id, &trimmed_goal, &trimmed_outcome).await,
                None => api::add_objective(&project_id, &trimmed_goal, &trimmed_outcome)
                    .await
                    .map(|_| ()),
            };
            pending.set(false);
            match result {
                Ok(()) => {
                    ctx.close_modal();
                    ctx.toast(
                        if edit_id.is_some() {
                            "Obiettivo aggiornato."
                        } else {
                            "Obiettivo aggiunto."
                        },
                        ToastKind::Success,
                    );
                    ctx.refresh_home();
                    ctx.reload_projects();
                    ctx.reload_habits();
                }
                Err(err) => fail(ctx, err, error),
            }
        });
    };

    view! {
        <ModalFrame title=title sub=sub>
            <form class="modal-form" on:submit=on_submit>
                <div class="modal-body">
                    <div class="field">
                        <label class="label" for="objective-goal">
                            "Obiettivo "
                            <span class="req">"*"</span>
                        </label>
                        <input
                            id="objective-goal"
                            class="input"
                            type="text"
                            placeholder="Es. Lanciare la demo"
                            prop:value=move || goal.get()
                            on:input=move |ev| goal.set(event_target_value(&ev))
                        />
                    </div>
                    <div class="field">
                        <label class="label" for="objective-outcome">"Risultato atteso"</label>
                        <input
                            id="objective-outcome"
                            class="input"
                            type="text"
                            placeholder="Es. per ottenere il primo utente reale"
                            prop:value=move || outcome.get()
                            on:input=move |ev| outcome.set(event_target_value(&ev))
                        />
                        <span class="hint">"Cosa cambia concretamente quando questo obiettivo è completato."</span>
                    </div>
                    <FormError error=error/>
                </div>
                <div class="modal-foot">
                    <button
                        type="button"
                        class="btn btn-secondary"
                        on:click=move |_| ctx.close_modal()
                    >
                        "Annulla"
                    </button>
                    <SubmitButton
                        pending=pending
                        label=if is_edit { "Salva obiettivo" } else { "Crea obiettivo" }
                        icon_name=if is_edit { "save" } else { "plus" }
                    />
                </div>
            </form>
        </ModalFrame>
    }
}

#[component]
fn StepModal(project_id: String, objective_id: String, step_id: Option<String>) -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let initial_text = step_id.as_ref().and_then(|id| {
        ctx.projects.get_untracked().and_then(|list| {
            list.into_iter()
                .flat_map(|project| project.objectives)
                .flat_map(|objective| objective.steps)
                .find(|step| &step.id == id)
                .map(|step| step.text)
        })
    });
    let text = RwSignal::new(initial_text.unwrap_or_default());
    let pending = RwSignal::new(false);
    let error = RwSignal::new(None::<String>);
    let is_edit = step_id.is_some();
    let title = if is_edit {
        "Modifica task"
    } else {
        "Nuovo task"
    };
    let sub = if is_edit {
        "Correggi il testo del task."
    } else {
        "Aggiungi un passo concreto: apparirà come prossimo task da completare."
    };
    let step_id_submit = step_id.clone();

    let on_submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        if pending.get_untracked() {
            return;
        }
        let trimmed = text.get_untracked().trim().to_string();
        if trimmed.is_empty() {
            error.set(Some("Il testo del task è obbligatorio.".to_string()));
            return;
        }
        error.set(None);
        pending.set(true);
        let project_id = project_id.clone();
        let objective_id = objective_id.clone();
        let edit_id = step_id_submit.clone();
        spawn_local(async move {
            let result = match &edit_id {
                Some(id) => api::edit_step(id, &trimmed).await,
                None => api::add_step(&project_id, &objective_id, &trimmed)
                    .await
                    .map(|_| ()),
            };
            pending.set(false);
            match result {
                Ok(()) => {
                    ctx.close_modal();
                    ctx.toast(
                        if edit_id.is_some() {
                            "Task aggiornato."
                        } else {
                            "Task aggiunto."
                        },
                        ToastKind::Success,
                    );
                    ctx.refresh_home();
                    ctx.reload_projects();
                    ctx.reload_habits();
                }
                Err(err) => fail(ctx, err, error),
            }
        });
    };

    view! {
        <ModalFrame title=title sub=sub>
            <form class="modal-form" on:submit=on_submit>
                <div class="modal-body">
                    <div class="field">
                        <label class="label" for="step-text">
                            "Task "
                            <span class="req">"*"</span>
                        </label>
                        <input
                            id="step-text"
                            class="input"
                            type="text"
                            placeholder="Es. Scrivere la landing page"
                            prop:value=move || text.get()
                            on:input=move |ev| text.set(event_target_value(&ev))
                        />
                    </div>
                    <FormError error=error/>
                </div>
                <div class="modal-foot">
                    <button
                        type="button"
                        class="btn btn-secondary"
                        on:click=move |_| ctx.close_modal()
                    >
                        "Annulla"
                    </button>
                    <SubmitButton
                        pending=pending
                        label=if is_edit { "Salva task" } else { "Aggiungi task" }
                        icon_name=if is_edit { "save" } else { "plus" }
                    />
                </div>
            </form>
        </ModalFrame>
    }
}

#[component]
fn BulkStepsModal(project_id: String, objective_id: String) -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let text = RwSignal::new(String::new());
    let pending = RwSignal::new(false);
    let error = RwSignal::new(None::<String>);

    let on_submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        if pending.get_untracked() {
            return;
        }
        let bulk_text = text.get_untracked().trim().to_string();
        if bulk_text.is_empty() {
            error.set(Some("Inserisci almeno un task.".to_string()));
            return;
        }
        error.set(None);
        pending.set(true);
        let project_id = project_id.clone();
        let objective_id = objective_id.clone();
        spawn_local(async move {
            let result = api::bulk_steps(&project_id, &objective_id, &bulk_text).await;
            pending.set(false);
            match result {
                Ok(_) => {
                    ctx.close_modal();
                    ctx.toast("Task aggiunti.", ToastKind::Success);
                    ctx.refresh_home();
                    ctx.reload_projects();
                    ctx.reload_habits();
                }
                Err(err) => fail(ctx, err, error),
            }
        });
    };

    view! {
        <ModalFrame
            title="Aggiungi più task"
            sub="Ogni riga (o frammento separato da ;) diventa un task nello stesso obiettivo."
        >
            <form class="modal-form" on:submit=on_submit>
                <div class="modal-body">
                    <div class="field">
                        <label class="label" for="bulk-steps">
                            "Elenco task "
                            <span class="req">"*"</span>
                        </label>
                        <textarea
                            id="bulk-steps"
                            class="textarea"
                            style="min-height:150px"
                            placeholder="Scrivere la landing page\nContattare 3 potenziali clienti\nPubblicare il primo post"
                            prop:value=move || text.get()
                            on:input=move |ev| text.set(event_target_value(&ev))
                        ></textarea>
                        <span class="hint">"Separa i task con un a capo o con ;."</span>
                    </div>
                    <FormError error=error/>
                </div>
                <div class="modal-foot">
                    <button
                        type="button"
                        class="btn btn-secondary"
                        on:click=move |_| ctx.close_modal()
                    >
                        "Annulla"
                    </button>
                    <SubmitButton
                        pending=pending
                        label="Aggiungi tutti"
                        loading_label="Aggiungo…"
                        icon_name="plus"
                    />
                </div>
            </form>
        </ModalFrame>
    }
}

#[component]
fn MoveStepModal(
    step_id: String,
    project_id: String,
    current_objective_id: String,
    objectives: Vec<(String, String)>,
) -> impl IntoView {
    let _ = project_id;
    let ctx = expect_context::<AppCtx>();
    let selected = RwSignal::new(String::new());
    let pending = RwSignal::new(false);
    let error = RwSignal::new(None::<String>);

    let on_submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        if pending.get_untracked() {
            return;
        }
        let target = selected.get_untracked();
        if target.is_empty() {
            error.set(Some("Scegli un obiettivo.".to_string()));
            return;
        }
        error.set(None);
        pending.set(true);
        let step_id = step_id.clone();
        spawn_local(async move {
            let result = api::move_step(&step_id, &target).await;
            pending.set(false);
            match result {
                Ok(()) => {
                    ctx.close_modal();
                    ctx.toast("Task spostato.", ToastKind::Success);
                    ctx.refresh_home();
                    ctx.reload_projects();
                    ctx.reload_habits();
                }
                Err(err) => fail(ctx, err, error),
            }
        });
    };

    let options = objectives
        .into_iter()
        .filter(|(id, _)| id != &current_objective_id)
        .map(|(id, goal)| view! { <option value=id.clone()>{goal}</option> })
        .collect_view();

    view! {
        <ModalFrame title="Sposta task" sub="Scegli l'obiettivo di destinazione." size="modal-sm">
            <form class="modal-form" on:submit=on_submit>
                <div class="modal-body">
                    <div class="field">
                        <label class="label" for="move-step-target">"Obiettivo di destinazione"</label>
                        <select
                            id="move-step-target"
                            class="select"
                            prop:value=move || selected.get()
                            on:change=move |ev| selected.set(event_target_value(&ev))
                        >
                            <option value="">"Scegli un obiettivo…"</option>
                            {options}
                        </select>
                    </div>
                    <FormError error=error/>
                </div>
                <div class="modal-foot">
                    <button
                        type="button"
                        class="btn btn-secondary"
                        on:click=move |_| ctx.close_modal()
                    >
                        "Annulla"
                    </button>
                    <SubmitButton
                        pending=pending
                        label="Sposta task"
                        loading_label="Sposto…"
                        icon_name="move"
                    />
                </div>
            </form>
        </ModalFrame>
    }
}

#[component]
fn HabitModal(habit_id: Option<String>, name: String) -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let name_value = RwSignal::new(name);
    let pending = RwSignal::new(false);
    let error = RwSignal::new(None::<String>);
    let is_edit = habit_id.is_some();
    let title = if is_edit {
        "Modifica abitudine"
    } else {
        "Nuova abitudine"
    };
    let sub = if is_edit {
        "Cambia il nome dell'abitudine personale."
    } else {
        "Aggiungi un'abitudine personale: ogni check vale +5 XP."
    };
    let habit_id_submit = habit_id.clone();

    let on_submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        if pending.get_untracked() {
            return;
        }
        let trimmed = name_value.get_untracked().trim().to_string();
        if trimmed.is_empty() {
            error.set(Some("Nome abitudine mancante.".to_string()));
            return;
        }
        error.set(None);
        pending.set(true);
        let edit_id = habit_id_submit.clone();
        spawn_local(async move {
            let result = match &edit_id {
                Some(id) => api::edit_habit(id, &trimmed).await,
                None => api::add_habit(&trimmed).await.map(|_| ()),
            };
            pending.set(false);
            match result {
                Ok(()) => {
                    ctx.close_modal();
                    ctx.toast(
                        if edit_id.is_some() {
                            "Abitudine aggiornata."
                        } else {
                            "Abitudine aggiunta."
                        },
                        ToastKind::Success,
                    );
                    ctx.refresh_home();
                    ctx.reload_habits();
                }
                Err(err) => fail(ctx, err, error),
            }
        });
    };

    view! {
        <ModalFrame title=title sub=sub size="modal-sm">
            <form class="modal-form" on:submit=on_submit>
                <div class="modal-body">
                    <div class="field">
                        <label class="label" for="habit-name">
                            "Nome abitudine "
                            <span class="req">"*"</span>
                        </label>
                        <input
                            id="habit-name"
                            class="input"
                            type="text"
                            placeholder="Es. Leggere 20 minuti"
                            prop:value=move || name_value.get()
                            on:input=move |ev| name_value.set(event_target_value(&ev))
                        />
                    </div>
                    <FormError error=error/>
                </div>
                <div class="modal-foot">
                    <button
                        type="button"
                        class="btn btn-secondary"
                        on:click=move |_| ctx.close_modal()
                    >
                        "Annulla"
                    </button>
                    <SubmitButton
                        pending=pending
                        label=if is_edit { "Salva abitudine" } else { "Crea abitudine" }
                        icon_name=if is_edit { "save" } else { "plus" }
                    />
                </div>
            </form>
        </ModalFrame>
    }
}

#[component]
pub fn ModalHost() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    move || match ctx.modal.get() {
        Some(Modal::Confirm {
            title,
            message,
            confirm_label,
            tone,
            action,
        }) => view! {
            <ConfirmModal
                title=title
                message=message
                confirm_label=confirm_label
                tone=tone
                action=action
            />
        }
        .into_any(),
        Some(Modal::Project { project_id }) => {
            view! { <ProjectModal project_id=project_id/> }.into_any()
        }
        Some(Modal::Objective {
            project_id,
            objective_id,
        }) => view! {
            <ObjectiveModal project_id=project_id objective_id=objective_id/>
        }
        .into_any(),
        Some(Modal::Step {
            project_id,
            objective_id,
            step_id,
        }) => view! {
            <StepModal project_id=project_id objective_id=objective_id step_id=step_id/>
        }
        .into_any(),
        Some(Modal::BulkSteps {
            project_id,
            objective_id,
        }) => view! {
            <BulkStepsModal project_id=project_id objective_id=objective_id/>
        }
        .into_any(),
        Some(Modal::MoveStep {
            step_id,
            project_id,
            current_objective_id,
            objectives,
        }) => view! {
            <MoveStepModal
                step_id=step_id
                project_id=project_id
                current_objective_id=current_objective_id
                objectives=objectives
            />
        }
        .into_any(),
        Some(Modal::Habit { habit_id, name }) => {
            view! { <HabitModal habit_id=habit_id name=name/> }.into_any()
        }
        None => ().into_any(),
    }
}
