//! Settings page: priority rules, appearance, account and value engine details.

use crate::api::{self, Config};
use crate::components::{BrandMark, Icon};
use crate::format;
use crate::icons;
use crate::state::{AppCtx, ToastKind};
use leptos::prelude::*;
use leptos::task::spawn_local;
use serde_json::json;

fn save_toggle(ctx: AppCtx, key: &'static str, value: bool, previous: Config) {
    if !ctx.acquire_busy("settings") {
        return;
    }
    let mut optimistic = previous.clone();
    if key == "enforcePriorityOrder" {
        optimistic.enforce_priority_order = value;
    } else {
        optimistic.limit_daily_tasks_by_priority = value;
    }
    ctx.settings.set(Some(optimistic));
    spawn_local(async move {
        let payload = if key == "enforcePriorityOrder" {
            json!({ "enforcePriorityOrder": value })
        } else {
            json!({ "limitDailyTasksByPriority": value })
        };
        let result = api::save_settings(payload).await;
        ctx.clear_busy("settings");
        match result {
            Ok(config) => {
                ctx.settings.set(Some(config));
                ctx.refresh_home();
                ctx.toast("Impostazioni salvate.", ToastKind::Success);
            }
            Err(error) => {
                ctx.settings.set(Some(previous));
                ctx.handle_error(error);
            }
        }
    });
}

#[component]
pub fn SettingsPage() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();

    Effect::new(move |_| {
        if ctx.settings.get().is_none() && !ctx.token.get_untracked().is_empty() {
            spawn_local(async move {
                match api::fetch_settings().await {
                    Ok(config) => ctx.settings.set(Some(config)),
                    Err(error) => ctx.handle_error(error),
                }
            });
        }
    });

    view! {
        <div>
            <div class="page-heading">
                <div>
                    <h2>"Impostazioni"</h2>
                    <p>"Regola come Vector applica l'ordine di priorità, personalizza l'aspetto e gestisci la sessione."</p>
                </div>
            </div>
            {move || match ctx.settings.get() {
                None => view! {
                    <div class="settings-grid">
                        <div class="settings-col">
                            <div class="skeleton" style="height:240px;border-radius:20px"></div>
                            <div class="skeleton" style="height:160px;border-radius:20px"></div>
                        </div>
                        <div class="settings-col">
                            <div class="skeleton" style="height:320px;border-radius:20px"></div>
                        </div>
                    </div>
                }
                .into_any(),
                Some(config) => view! { <SettingsContent config=config/> }.into_any(),
            }}
        </div>
    }
}

#[component]
fn SettingsContent(config: Config) -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let enforce_config = config.clone();
    let limit_config = config.clone();
    let toggle_enforce = move |_| {
        save_toggle(
            ctx,
            "enforcePriorityOrder",
            !enforce_config.enforce_priority_order,
            enforce_config.clone(),
        );
    };
    let toggle_limit = move |_| {
        save_toggle(
            ctx,
            "limitDailyTasksByPriority",
            !limit_config.limit_daily_tasks_by_priority,
            limit_config.clone(),
        );
    };

    let theme_options = [
        ("system", "Sistema", "monitor"),
        ("light", "Chiaro", "sun"),
        ("dark", "Scuro", "moon"),
    ]
    .into_iter()
    .map(|(pref, label, icon_name)| {
        view! {
            <button
                type="button"
                class=move || {
                    format!(
                        "theme-option{}",
                        if ctx.theme_pref.get() == pref { " active" } else { "" }
                    )
                }
                aria-pressed=move || (ctx.theme_pref.get() == pref).to_string()
                on:click=move |_| ctx.set_theme(pref)
            >
                <span class="ico" inner_html=icons::svg(icon_name)></span>
                {label}
            </button>
        }
    })
    .collect_view();

    view! {
        <div class="settings-grid">
            <div class="settings-col">
                <div class="card">
                    <div class="card-head bordered">
                        <div>
                            <div class="card-title">
                                <span class="ico" inner_html=icons::svg("shield")></span>
                                "Ordine di priorità"
                            </div>
                            <div class="card-sub">"Regole che Vector applica in Oggi"</div>
                        </div>
                    </div>
                    <div class="setting-row">
                        <div class="setting-info">
                            <div class="setting-title">
                                "Lo devi fare!!!!"
                                <span class="setting-quote">"enforcePriorityOrder"</span>
                            </div>
                            <div class="setting-desc">
                                "Blocca il completamento di uno step su un progetto se un progetto a priorità più alta non ha ancora ricevuto nessuno step oggi. Prima il più importante."
                            </div>
                        </div>
                        <button
                            type="button"
                            class="switch"
                            role="switch"
                            aria-label="Attiva Lo devi fare"
                            aria-checked=config.enforce_priority_order.to_string()
                            disabled=move || ctx.busy.get().is_some()
                            on:click=toggle_enforce
                        ></button>
                    </div>
                    <div class="setting-row">
                        <div class="setting-info">
                            <div class="setting-title">
                                "Non esagerare!!"
                                <span class="setting-quote">"limitDailyTasksByPriority"</span>
                            </div>
                            <div class="setting-desc">
                                "Limita gli step completabili al giorno per progetto in base alla priorità: 5 per il 1° progetto, 4 per il 2°, fino a 1 per il 5°. Dal 6° progetto in poi è bloccato finché uno dei primi 5 non viene archiviato. Evita di passare la giornata solo sui progetti meno prioritari."
                            </div>
                        </div>
                        <button
                            type="button"
                            class="switch"
                            role="switch"
                            aria-label="Attiva Non esagerare"
                            aria-checked=config.limit_daily_tasks_by_priority.to_string()
                            disabled=move || ctx.busy.get().is_some()
                            on:click=toggle_limit
                        ></button>
                    </div>
                </div>

                <div class="card">
                    <div class="card-head bordered">
                        <div>
                            <div class="card-title">
                                <span class="ico" inner_html=icons::svg("sparkles")></span>
                                "Aspetto"
                            </div>
                            <div class="card-sub">"Tema dell'interfaccia"</div>
                        </div>
                    </div>
                    <div class="theme-options">{theme_options}</div>
                </div>

                <div class="card">
                    <div class="card-head bordered">
                        <div>
                            <div class="card-title">
                                <span class="ico" inner_html=icons::svg("shield")></span>
                                "Account"
                            </div>
                            <div class="card-sub">"Sessione e accesso"</div>
                        </div>
                    </div>
                    <div class="account-row">
                        <span class="avatar">{move || format::initials(&ctx.email.get())}</span>
                        <div class="grow">
                            <div class="side-user-name">{move || ctx.email.get()}</div>
                            <div class="side-user-role">"Sessione attiva · token JWT"</div>
                        </div>
                        <button
                            type="button"
                            class="btn btn-secondary btn-sm"
                            on:click=move |_| ctx.logout()
                        >
                            <Icon name="logout"/>
                            "Esci"
                        </button>
                    </div>
                </div>
            </div>

            <div class="settings-col">
                <div class="card">
                    <div class="card-head bordered">
                        <div>
                            <div class="card-title">
                                <span class="ico" inner_html=icons::svg("dollar")></span>
                                "Motore del valore"
                            </div>
                            <div class="card-sub">"Come Vector calcola la classifica dei progetti"</div>
                        </div>
                    </div>
                    <div class="value-engine">
                        <div class="formula">
                            <div class="formula-step">
                                <span class="formula-num">"1"</span>
                                <div>
                                    <strong>"Valore in dollari"</strong>
                                    <span>" — prima i progetti che valgono di più. È il dato obbligatorio per creare un progetto."</span>
                                </div>
                            </div>
                            <div class="formula-step">
                                <span class="formula-num">"2"</span>
                                <div>
                                    <strong>"Urgenza"</strong>
                                    <span>" — a parità di valore, vince il progetto più urgente (1–5)."</span>
                                </div>
                            </div>
                            <div class="formula-step">
                                <span class="formula-num">"3"</span>
                                <div>
                                    <strong>"Sforzo"</strong>
                                    <span>" — a parità di valore e urgenza, vince il progetto meno impegnativo (1–5)."</span>
                                </div>
                            </div>
                            <div class="formula-step">
                                <span class="formula-num">"4"</span>
                                <div>
                                    <strong>"Ordine manuale"</strong>
                                    <span>" — ultimo criterio di spareggio tra progetti equivalenti."</span>
                                </div>
                            </div>
                        </div>
                        <div class="formula-code" inner_html=r#"<span class="c-emerald">rank</span> = sort(activeProjects, [<br/>  <span class="c-emerald">valueDollars</span>  desc,<br/>  <span class="c-amber">urgency</span>       desc,<br/>  <span class="c-rose">effort</span>        asc,<br/>  manualOrder     asc,<br/>])"#></div>
                        <div class="hint">
                            "La priorità viene ricalcolata a ogni modifica di progetto. Un progetto entra in classifica solo quando ha almeno un obiettivo con task aperti."
                        </div>
                    </div>
                </div>

                <div class="card about-card">
                    <BrandMark size=40/>
                    <div>
                        <b>"Vector"</b>
                        <span>"Focus Command Center · v0.1.0 · Rust + axum + Leptos/WASM"</span>
                    </div>
                </div>
            </div>
        </div>
    }
}
