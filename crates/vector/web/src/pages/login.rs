//! Login screen with a split hero layout.

use crate::api;
use crate::components::BrandMark;
use crate::icons;
use crate::state::{resolved_theme, AppCtx, ToastKind};
use gloo_timers::future::TimeoutFuture;
use leptos::prelude::*;
use leptos::task::spawn_local;

fn trigger_shake(shake: RwSignal<bool>) {
    shake.set(true);
    spawn_local(async move {
        TimeoutFuture::new(480).await;
        shake.set(false);
    });
}

#[component]
pub fn Login() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let email = RwSignal::new(String::new());
    let password = RwSignal::new(String::new());
    let show_password = RwSignal::new(false);
    let error = RwSignal::new(Option::<String>::None);
    let submitting = RwSignal::new(false);
    let shake = RwSignal::new(false);

    let on_submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        if submitting.get_untracked() {
            return;
        }
        let email_value = email.get_untracked().trim().to_string();
        let password_value = password.get_untracked();
        if email_value.is_empty() || password_value.is_empty() {
            error.set(Some("Email e password sono obbligatorie.".to_string()));
            trigger_shake(shake);
            return;
        }
        error.set(None);
        submitting.set(true);
        spawn_local(async move {
            match api::login(&email_value, &password_value).await {
                Ok((token, stored_email)) => {
                    api::save_session(&token, &stored_email);
                    email.set(String::new());
                    password.set(String::new());
                    ctx.email.set(stored_email);
                    ctx.token.set(token);
                    ctx.toast("Accesso effettuato. Buon lavoro!", ToastKind::Success);
                }
                Err(err) => {
                    error.set(Some(err.message));
                    submitting.set(false);
                    trigger_shake(shake);
                }
            }
        });
    };

    view! {
        <div class="login-page">
            <section class="login-art" aria-hidden="true">
                <span class="orb orb-1"></span>
                <span class="orb orb-2"></span>
                <span class="orb orb-3"></span>
                <div class="login-art-inner">
                    <div class="brand">
                        <BrandMark size=40/>
                        <div class="brand-text">
                            <div class="brand-name">"Vector"</div>
                            <div class="brand-tag">"Focus Command Center"</div>
                        </div>
                    </div>
                    <div class="login-hero">
                        <span class="login-kicker">
                            <span class="ico" inner_html=icons::svg("sparkles")></span>
                            "Il tuo sistema operativo personale"
                        </span>
                        <h1>
                            "Fai prima ciò che "
                            <em>"vale di più"</em>
                            "."
                        </h1>
                        <p>
                            "Vector ordina i tuoi progetti in base al valore reale in dollari, ti mostra l'unico prossimo passo da fare oggi e trasforma obiettivi e abitudini in una macchina di costanza."
                        </p>
                        <div class="login-points">
                            <div class="login-point">
                                <span class="login-point-icon" inner_html=icons::svg("dollar")></span>
                                <strong>"Priorità per valore"</strong>
                                <span>"I progetti si ordinano in classifica in base a quanto valgono davvero."</span>
                            </div>
                            <div class="login-point">
                                <span class="login-point-icon" inner_html=icons::svg("zap")></span>
                                <strong>"Un passo alla volta"</strong>
                                <span>"Ogni giorno sai esattamente da quale step partire."</span>
                            </div>
                            <div class="login-point">
                                <span class="login-point-icon" inner_html=icons::svg("target")></span>
                                <strong>"Obiettivi e costanza"</strong>
                                <span>"Trasforma i progetti in risultati e abitudini quotidiane."</span>
                            </div>
                        </div>
                    </div>
                    <div class="login-art-foot">
                        <span class="ico" inner_html=icons::svg("shield")></span>
                        "Metodo Vector · Valore, focus, costanza"
                    </div>
                </div>
            </section>

            <section class="login-panel">
                <button
                    type="button"
                    class="icon-btn login-theme-toggle"
                    title="Cambia tema"
                    aria-label="Cambia tema"
                    on:click=move |_| ctx.toggle_theme()
                >
                    <span
                        class="ico"
                        inner_html=move || {
                            let dark = resolved_theme(&ctx.theme_pref.get()) == "dark";
                            icons::svg(if dark { "sun" } else { "moon" })
                        }
                    ></span>
                </button>
                <div class="login-card">
                    <div class="login-card-head">
                        <div class="brand mobile-brand">
                            <BrandMark/>
                            <div class="brand-text">
                                <div class="brand-name">"Vector"</div>
                                <div class="brand-tag">"Focus Command Center"</div>
                            </div>
                        </div>
                        <h2>"Bentornato"</h2>
                        <p>"Accedi per riprendere il tuo focus quotidiano."</p>
                    </div>
                    <form
                        class=move || {
                            format!(
                                "login-form{}",
                                if shake.get() { " shake" } else { "" }
                            )
                        }
                        on:submit=on_submit
                        novalidate=true
                    >
                        <div class="field">
                            <label class="label" for="login-email">"Email"</label>
                            <div class="input-icon-wrap">
                                <span class="ico" inner_html=icons::svg("mail")></span>
                                <input
                                    id="login-email"
                                    class="input"
                                    type="email"
                                    name="email"
                                    autocomplete="email"
                                    placeholder="nome@esempio.it"
                                    prop:value=move || email.get()
                                    on:input=move |ev| email.set(event_target_value(&ev))
                                />
                            </div>
                        </div>
                        <div class="field">
                            <label class="label" for="login-password">"Password"</label>
                            <div class="input-icon-wrap">
                                <span class="ico" inner_html=icons::svg("key")></span>
                                <input
                                    id="login-password"
                                    class="input"
                                    type=move || {
                                        if show_password.get() { "text" } else { "password" }
                                    }
                                    name="password"
                                    autocomplete="current-password"
                                    placeholder="La tua password"
                                    prop:value=move || password.get()
                                    on:input=move |ev| password.set(event_target_value(&ev))
                                />
                                <button
                                    type="button"
                                    class="input-action"
                                    aria-label="Mostra o nascondi password"
                                    on:click=move |_| show_password.update(|value| *value = !*value)
                                >
                                    <span
                                        class="ico"
                                        inner_html=move || {
                                            icons::svg(
                                                if show_password.get() { "eyeOff" } else { "eye" },
                                            )
                                        }
                                    ></span>
                                </button>
                            </div>
                        </div>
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
                        <button
                            type="submit"
                            class="btn btn-primary btn-lg login-submit"
                            disabled=move || submitting.get()
                        >
                            {move || {
                                if submitting.get() {
                                    view! {
                                        <span class="ico spin" inner_html=icons::svg("refresh")></span>
                                        "Accesso in corso…"
                                    }
                                        .into_any()
                                } else {
                                    view! {
                                        "Accedi"
                                        <span class="ico" inner_html=icons::svg("arrowRight")></span>
                                    }
                                        .into_any()
                                }
                            }}
                        </button>
                    </form>
                    <div class="login-foot">
                        <span class="ico" inner_html=icons::svg("shield")></span>
                        "Accesso protetto con token JWT. I dati restano nel tuo database."
                    </div>
                </div>
            </section>
        </div>
    }
}
