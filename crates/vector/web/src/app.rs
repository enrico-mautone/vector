//! Application shell, navigation, toasts and route rendering.

use crate::components::{BrandMark, Icon};
use crate::format;
use crate::icons;
use crate::modals::ModalHost;
use crate::pages::habits::HabitsPage;
use crate::pages::home::HomePage;
use crate::pages::login::Login;
use crate::pages::projects::{ArchivedPage, ProjectsPage};
use crate::pages::settings::SettingsPage;
use crate::state::{resolved_theme, AppCtx, Route, ToastKind};
use leptos::prelude::*;

#[component]
pub fn App() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    view! {
        {move || {
            if ctx.token.get().is_empty() {
                view! { <Login/> }.into_any()
            } else {
                view! { <Shell/> }.into_any()
            }
        }}
        <ToastHost/>
    }
}

fn on_nav_click(ev: leptos::ev::MouseEvent, ctx: AppCtx, route: Route) {
    ev.prevent_default();
    ctx.navigate(route);
}

fn route_subtitle(ctx: AppCtx) -> String {
    match ctx.route.get() {
        Route::Home => match ctx.home.get() {
            Some(home) => format!(
                "{} · {}",
                format::greeting(),
                format::fmt_date_long(&home.today)
            ),
            None => format::greeting().to_string(),
        },
        Route::Projects => "Ordinati per valore: prima i progetti che valgono di più".to_string(),
        Route::Habits => "Costanza nel tempo, abitudini automatiche e personali".to_string(),
        Route::Archived => "Progetti archiviati in sola lettura".to_string(),
        Route::Settings => "Regole di priorità, aspetto e account".to_string(),
    }
}

fn active_class(ctx: AppCtx, route: Route) -> String {
    format!(
        "side-link{}",
        if ctx.route.get() == route {
            " active"
        } else {
            ""
        }
    )
}

fn bottom_class(ctx: AppCtx, route: Route) -> String {
    format!(
        "bottom-link{}",
        if ctx.route.get() == route {
            " active"
        } else {
            ""
        }
    )
}

#[component]
fn Shell() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();

    Effect::new(move |_| {
        if ctx.token.get_untracked().is_empty() {
            return;
        }
        ctx.refresh_home();
    });

    view! {
        <div
            class=move || {
                let mut classes = vec!["app-shell"];
                if ctx.sidebar_collapsed.get() {
                    classes.push("collapsed");
                }
                if ctx.sidebar_open.get() {
                    classes.push("sidebar-open");
                }
                classes.join(" ")
            }
        >
            <aside class="sidebar">
                <div class="side-head">
                    <a class="brand" href="/" on:click=move |ev| on_nav_click(ev, ctx, Route::Home)>
                        <BrandMark/>
                        <div class="brand-text">
                            <div class="brand-name">"Vector"</div>
                            <div class="brand-tag">"Focus Command Center"</div>
                        </div>
                    </a>
                    <button
                        type="button"
                        class="side-collapse"
                        title="Comprimi menu"
                        aria-label="Comprimi menu"
                        on:click=move |_| ctx.sidebar_collapsed.update(|value| *value = !*value)
                    >
                        <Icon name="panelLeft"/>
                    </button>
                </div>

                <nav class="side-nav" aria-label="Navigazione principale">
                    <div class="side-section-label">"Comando"</div>
                    <a
                        href="/"
                        class=move || active_class(ctx, Route::Home)
                        on:click=move |ev| on_nav_click(ev, ctx, Route::Home)
                    >
                        <span class="ico" inner_html=icons::svg("today")></span>
                        <span class="side-label">"Oggi"</span>
                    </a>
                    <a
                        href="/projects"
                        class=move || active_class(ctx, Route::Projects)
                        on:click=move |ev| on_nav_click(ev, ctx, Route::Projects)
                    >
                        <span class="ico" inner_html=icons::svg("folder")></span>
                        <span class="side-label">"Progetti"</span>
                        <span class="side-link-badge">
                            {move || {
                                ctx.home
                                    .get()
                                    .map(|home| home.actions_today.len())
                                    .unwrap_or(0)
                            }}
                        </span>
                    </a>
                    <a
                        href="/habits"
                        class=move || active_class(ctx, Route::Habits)
                        on:click=move |ev| on_nav_click(ev, ctx, Route::Habits)
                    >
                        <span class="ico" inner_html=icons::svg("habits")></span>
                        <span class="side-label">"Abitudini"</span>
                        <span class="side-link-badge">
                            {move || {
                                ctx.home
                                    .get()
                                    .map(|home| {
                                        let done = home
                                            .habits_status
                                            .iter()
                                            .filter(|habit| habit.done_today)
                                            .count();
                                        format!("{done}/{}", home.habits_status.len())
                                    })
                                    .unwrap_or_else(|| "0/0".to_string())
                            }}
                        </span>
                    </a>
                    <a
                        href="/archived"
                        class=move || active_class(ctx, Route::Archived)
                        on:click=move |ev| on_nav_click(ev, ctx, Route::Archived)
                    >
                        <span class="ico" inner_html=icons::svg("archive")></span>
                        <span class="side-label">"Archiviati"</span>
                    </a>
                </nav>

                <div class="side-spacer"></div>

                <nav class="side-nav" aria-label="Impostazioni">
                    <a
                        href="/settings"
                        class=move || active_class(ctx, Route::Settings)
                        on:click=move |ev| on_nav_click(ev, ctx, Route::Settings)
                    >
                        <span class="ico" inner_html=icons::svg("settings")></span>
                        <span class="side-label">"Impostazioni"</span>
                    </a>
                </nav>

                {move || match ctx.home.get() {
                    None => view! {
                        <div class="side-xp-card">
                            <div class="side-xp-top">
                                <span class="side-xp-level">
                                    <span class="ico" inner_html=icons::svg("sparkles")></span>
                                    "Livello"
                                </span>
                            </div>
                            <div class="side-xp-title">"Caricamento…"</div>
                            <div class="side-xp-meta">"—"</div>
                            <div class="side-xp-progress"><span></span></div>
                        </div>
                    }
                    .into_any(),
                    Some(home) => {
                        let game = home.gamification;
                        let pct = game.level_pct();
                        view! {
                            <div class="side-xp-card">
                                <div class="side-xp-top">
                                    <span class="side-xp-level">
                                        <span class="ico" inner_html=icons::svg("sparkles")></span>
                                        {format!("Livello {}", game.level)}
                                    </span>
                                </div>
                                <div class="side-xp-title">{game.level_title.clone()}</div>
                                <div class="side-xp-meta">
                                    {format!(
                                        "{} XP · {} / {} XP oggi",
                                        format::fmt_int(game.xp),
                                        game.today_xp,
                                        game.daily_xp_goal
                                    )}
                                </div>
                                <div class="side-xp-progress">
                                    <span style=format!("width:{pct:.1}%")></span>
                                </div>
                                <div class="side-xp-foot">
                                    <span>
                                        {format!(
                                            "{} / {} XP",
                                            format::fmt_int(game.level_progress),
                                            format::fmt_int(game.level_span)
                                        )}
                                    </span>
                                    <span>{format!("Lvl {}", game.level + 1)}</span>
                                </div>
                            </div>
                        }
                        .into_any()
                    }
                }}

                <div class="side-foot">
                    <span class="avatar">{move || format::initials(&ctx.email.get())}</span>
                    <div class="side-user">
                        <div class="side-user-name">{move || ctx.email.get()}</div>
                        <div class="side-user-role">"Sessione attiva"</div>
                    </div>
                    <button
                        type="button"
                        class="side-logout"
                        title="Esci"
                        aria-label="Esci"
                        on:click=move |_| ctx.logout()
                    >
                        <Icon name="logout"/>
                    </button>
                </div>
            </aside>

            <div class="sidebar-scrim" on:click=move |_| ctx.sidebar_open.set(false)></div>

            <div class="main">
                <header class="topbar">
                    <div class="topbar-inner">
                        <button
                            type="button"
                            class="icon-btn menu-btn"
                            title="Apri menu"
                            aria-label="Apri menu"
                            on:click=move |_| ctx.sidebar_open.set(true)
                        >
                            <Icon name="menu"/>
                        </button>
                        <div class="topbar-title-wrap">
                            <div class="topbar-title">{move || ctx.route.get().title()}</div>
                            <div class="topbar-sub">{move || route_subtitle(ctx)}</div>
                        </div>
                        <div class="topbar-right">
                            <span class="topbar-chip" title="XP di oggi">
                                <span class="ico" inner_html=icons::svg("zap")></span>
                                <b>
                                    {move || {
                                        ctx.home
                                            .get()
                                            .map(|home| home.gamification.today_xp)
                                            .unwrap_or(0)
                                    }}
                                </b>
                                <span>
                                    {move || {
                                        format!(
                                            "/ {} XP oggi",
                                            ctx.home
                                                .get()
                                                .map(|home| home.gamification.daily_xp_goal)
                                                .unwrap_or(100)
                                        )
                                    }}
                                </span>
                            </span>
                            <button
                                type="button"
                                class="icon-btn"
                                title="Cambia tema"
                                aria-label="Cambia tema"
                                on:click=move |_| ctx.toggle_theme()
                            >
                                <span
                                    class="ico"
                                    inner_html=move || {
                                        let dark =
                                            resolved_theme(&ctx.theme_pref.get()) == "dark";
                                        icons::svg(if dark { "sun" } else { "moon" })
                                    }
                                ></span>
                            </button>
                        </div>
                    </div>
                </header>

                <div class="page">
                    <div class="page-inner">
                        {move || {
                            let page = match ctx.route.get() {
                                Route::Home => view! { <HomePage/> }.into_any(),
                                Route::Projects => view! { <ProjectsPage/> }.into_any(),
                                Route::Habits => view! { <HabitsPage/> }.into_any(),
                                Route::Archived => view! { <ArchivedPage/> }.into_any(),
                                Route::Settings => view! { <SettingsPage/> }.into_any(),
                            };
                            view! { <div class="page-enter">{page}</div> }.into_any()
                        }}
                    </div>
                </div>
            </div>

            <nav class="bottom-nav" aria-label="Navigazione mobile">
                <a
                    href="/"
                    class=move || bottom_class(ctx, Route::Home)
                    on:click=move |ev| on_nav_click(ev, ctx, Route::Home)
                >
                    <span class="ico" inner_html=icons::svg("today")></span>
                    <span>"Oggi"</span>
                </a>
                <a
                    href="/projects"
                    class=move || bottom_class(ctx, Route::Projects)
                    on:click=move |ev| on_nav_click(ev, ctx, Route::Projects)
                >
                    <span class="ico" inner_html=icons::svg("folder")></span>
                    <span>"Progetti"</span>
                </a>
                <a
                    href="/habits"
                    class=move || bottom_class(ctx, Route::Habits)
                    on:click=move |ev| on_nav_click(ev, ctx, Route::Habits)
                >
                    <span class="ico" inner_html=icons::svg("habits")></span>
                    <span>"Abitudini"</span>
                </a>
                <a
                    href="/settings"
                    class=move || bottom_class(ctx, Route::Settings)
                    on:click=move |ev| on_nav_click(ev, ctx, Route::Settings)
                >
                    <span class="ico" inner_html=icons::svg("settings")></span>
                    <span>"Impostazioni"</span>
                </a>
            </nav>

            <ModalHost/>
        </div>
    }
}

#[component]
fn ToastHost() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    view! {
        <div class="toast-stack" aria-live="polite">
            {move || {
                ctx.toasts
                    .get()
                    .into_iter()
                    .map(|toast| {
                        let (class, icon_name) = match toast.kind {
                            ToastKind::Success => ("success", "checkCircle"),
                            ToastKind::Error => ("error", "alert"),
                            ToastKind::Info => ("info", "info"),
                        };
                        let id = toast.id;
                        view! {
                            <div class=format!("toast {class}") role="status">
                                <span class="toast-icon" inner_html=icons::svg(icon_name)></span>
                                <div class="toast-msg">{toast.message}</div>
                                <button
                                    type="button"
                                    class="toast-close"
                                    aria-label="Chiudi notifica"
                                    on:click=move |_| ctx.dismiss_toast(id)
                                >
                                    <span class="ico" inner_html=icons::svg("x")></span>
                                </button>
                            </div>
                        }
                    })
                    .collect_view()
            }}
        </div>
    }
}
