//! "Oggi" dashboard: stats, focus of the day, priority queue, gamification and habits.

use crate::actions;
use crate::api::{self, ActionProject, Gamification, HomeData, Quote};
use crate::components::{
    cta_for, skeleton_home, ActionCard, Cta, EmptyState, HabitRow, Icon, StatCard,
};
use crate::format;
use crate::icons;
use crate::state::{AppCtx, ConfirmAction, ConfirmTone, Modal, Route};
use leptos::prelude::*;

#[component]
pub fn HomePage() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    view! {
        {move || match ctx.home.get() {
            None => skeleton_home(),
            Some(home) => view! { <HomeContent home=home/> }.into_any(),
        }}
    }
}

#[component]
fn HomeContent(home: HomeData) -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let actions = home.actions_today.clone();
    let ranked: Vec<ActionProject> = actions.iter().filter(|a| a.has_backlog).cloned().collect();

    let focus = actions
        .iter()
        .find(|action| action.workable && !action.done_today)
        .cloned()
        .or_else(|| actions.iter().find(|action| action.workable).cloned());

    let focus_id = focus.as_ref().map(|action| action.id.clone());
    let remaining: Vec<ActionProject> = actions
        .iter()
        .filter(|action| Some(&action.id) != focus_id.as_ref())
        .cloned()
        .collect();

    let game = home.gamification.clone();
    let total_habits = home.habits_status.len();
    let done_habits = home
        .habits_status
        .iter()
        .filter(|habit| habit.done_today)
        .count();

    // Stats
    let active_projects = actions.len();
    let value_meta = if game.value_unlocked > 0.0 {
        format!(
            "{} attivi · {} incassati",
            active_projects,
            format::fmt_money(game.value_unlocked, true)
        )
    } else if active_projects == 0 {
        "Nessun progetto attivo".to_string()
    } else {
        format!("{active_projects} progetti attivi in gioco")
    };
    let level_meta = format!(
        "{} / {} XP verso il livello {}",
        game.xp,
        game.next_level_xp,
        game.level + 1
    );
    let today_meta = if game.today_xp >= game.daily_xp_goal {
        "Obiettivo giornaliero raggiunto".to_string()
    } else {
        format!(
            "Ancora {} XP per l'obiettivo",
            game.daily_xp_goal - game.today_xp
        )
    };
    let habits_meta = if total_habits == 0 {
        "Nessuna abitudine".to_string()
    } else if done_habits == total_habits {
        "Tutte completate per oggi".to_string()
    } else {
        format!(
            "{} da completare · serie {} g",
            total_habits - done_habits,
            game.day_streak
        )
    };

    let focus_view = focus
        .clone()
        .map(|action| view! { <FocusCard action=action/> });
    let has_ranked = !ranked.is_empty();
    let queue_title = if has_ranked {
        "Coda prioritaria"
    } else {
        "I tuoi progetti"
    };
    let queue_sub = if has_ranked {
        "Dopo il focus di oggi, in ordine di valore"
    } else {
        "Aggiungi task ai progetti per farli entrare in classifica"
    };

    let actions_for_blocking = actions.clone();
    let queue_views: Vec<_> = remaining
        .iter()
        .enumerate()
        .map(|(index, action)| {
            let blocking = if action.workable || !action.has_backlog {
                None
            } else {
                action.priority_rank.and_then(|rank| {
                    actions_for_blocking
                        .iter()
                        .filter(|other| {
                            other.has_backlog
                                && !other.done_today
                                && other.priority_rank.is_some_and(|r| r < rank)
                        })
                        .min_by_key(|other| other.priority_rank.unwrap_or(usize::MAX))
                        .map(|other| other.name.clone())
                })
            };
            view! { <ActionCard action=action.clone() blocking=blocking index=index/> }
        })
        .collect_view();

    let empty_cta = {
        view! {
            <EmptyState
                icon_name="folder"
                title="Nessun progetto attivo"
                text="Crea il tuo primo progetto, dichiara quanto vale in dollari e aggiungi gli step per iniziare a lavorarci oggi."
            >
                <button
                    type="button"
                    class="btn btn-primary"
                    on:click=move |_| ctx.open_modal(Modal::Project { project_id: None })
                >
                    <Icon name="plus"/>
                    "Nuovo progetto"
                </button>
            </EmptyState>
        }
    };

    let queue_section = if actions.is_empty() {
        view! { <div class="card card-pad">{empty_cta}</div> }.into_any()
    } else if remaining.is_empty() {
        view! {
            <div class="home-section">
                <div class="home-section-head">
                    <div class="home-section-title">
                        <span class="ico" inner_html=icons::svg("layers")></span>
                        {queue_title}
                    </div>
                    <span class="home-section-sub">"Nessun altro progetto in coda"</span>
                </div>
                <div class="card card-pad muted">
                    "Hai completato almeno uno step su tutti i progetti attivi: torna domani per continuare la serie."
                </div>
            </div>
        }
        .into_any()
    } else {
        view! {
            <div class="home-section">
                <div class="home-section-head">
                    <div class="home-section-title">
                        <span class="ico" inner_html=icons::svg("layers")></span>
                        {queue_title}
                        <span class="badge badge-muted">{remaining.len()}</span>
                    </div>
                    <span class="home-section-sub">{queue_sub}</span>
                </div>
                <div class="action-list">{queue_views}</div>
            </div>
        }
        .into_any()
    };

    let roadmap_view = (!ranked.is_empty()).then(|| view! { <Roadmap actions=ranked.clone()/> });
    let quote_view = home
        .quote
        .clone()
        .filter(|quote| !quote.text.trim().is_empty())
        .map(|quote| view! { <QuoteCard quote=quote/> });
    let gamify_view = view! { <GamifyCard game=game.clone()/> };

    view! {
        <div>
            <div class="stats-grid stagger">
                <StatCard
                    tone="emerald"
                    icon_name="dollar"
                    label="Valore attivo"
                    value=format::fmt_money(game.value_active, true)
                    meta=value_meta
                />
                <StatCard
                    tone="violet"
                    icon_name="trophy"
                    label="Livello"
                    value=game.level.to_string()
                    unit=game.level_title.clone()
                    meta=level_meta
                />
                <StatCard
                    tone="amber"
                    icon_name="zap"
                    label="XP di oggi"
                    value=game.today_xp.to_string()
                    unit=format!("/ {} XP", game.daily_xp_goal)
                    meta=today_meta
                />
                <StatCard
                    tone="sky"
                    icon_name="habits"
                    label="Abitudini oggi"
                    value=format!("{done_habits}/{total_habits}")
                    meta=habits_meta
                />
            </div>

            <div class="home-layout">
                <div class="home-main">
                    {focus_view}
                    {roadmap_view}
                    {queue_section}
                </div>
                <div class="home-side">
                    {quote_view}
                    {gamify_view}
                    <HabitsTodayCard habits=home.habits_status.clone() done=done_habits total=total_habits/>
                </div>
            </div>
        </div>
    }
}

#[component]
fn QuoteCard(quote: Quote) -> impl IntoView {
    let author = quote
        .author
        .clone()
        .filter(|author| !author.trim().is_empty())
        .map(|author| view! { <div class="quote-author">{format!("— {}", author.trim())}</div> });
    view! {
        <div class="quote-card">
            <span class="quote-icon" inner_html=icons::svg("sparkles")></span>
            <div>
                <div class="quote-text">{quote.text.trim().to_string()}</div>
                {author}
            </div>
        </div>
    }
}

#[component]
fn GamifyCard(game: Gamification) -> impl IntoView {
    let level_pct = game.level_pct();
    let daily_pct = game.daily_pct();
    let ring_offset = 125.66 * (1.0 - level_pct / 100.0);
    let daily_done = game.today_xp >= game.daily_xp_goal;
    view! {
        <div class="card card-pad gamify-card">
            <div class="gamify-head">
                <div class="ring-wrap">
                    <svg class="ring" viewBox="0 0 52 52" aria-hidden="true">
                        <circle class="ring-track" cx="26" cy="26" r="20"></circle>
                        <circle
                            class="ring-fill"
                            cx="26"
                            cy="26"
                            r="20"
                            style=format!("stroke-dashoffset:{ring_offset:.1}")
                        ></circle>
                    </svg>
                    <span class="ring-center">
                        {game.level}
                        <small>"lvl"</small>
                    </span>
                </div>
                <div>
                    <div class="gamify-title">{game.level_title.clone()}</div>
                    <div class="gamify-sub">
                        {format!(
                            "{} XP totali · prossimo livello a {} XP",
                            format::fmt_int(game.xp),
                            format::fmt_int(game.next_level_xp)
                        )}
                    </div>
                </div>
            </div>
            <div class="gamify-xp-row">
                <span>"Progresso livello"</span>
                <span>
                    {format!("{} / {} XP", format::fmt_int(game.level_progress), format::fmt_int(game.level_span))}
                </span>
            </div>
            <div class="progress">
                <span class="progress-bar" style=format!("width:{level_pct:.1}%")></span>
            </div>

            <div class="gamify-daily">
                <div class="gamify-daily-head">
                    <span>
                        <span class="ico" inner_html=icons::svg("zap")></span>
                        "Obiettivo quotidiano"
                    </span>
                    <b>{format!("{}/{} XP", game.today_xp, game.daily_xp_goal)}</b>
                </div>
                <div class=format!("progress {}", if daily_done { "emerald" } else { "amber" })>
                    <span class="progress-bar" style=format!("width:{daily_pct:.1}%")></span>
                </div>
            </div>

            <div class="gamify-mini-grid">
                <div class="gamify-mini">
                    <b>{game.steps_done}</b>
                    <span>"Step fatti"</span>
                </div>
                <div class="gamify-mini">
                    <b>{game.objectives_done}</b>
                    <span>"Obiettivi"</span>
                </div>
                <div class="gamify-mini">
                    <b>{game.projects_done}</b>
                    <span>"Progetti"</span>
                </div>
            </div>
        </div>
    }
}

#[component]
fn HabitsTodayCard(habits: Vec<api::HabitStatus>, done: usize, total: usize) -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let rows: Vec<_> = habits
        .into_iter()
        .map(|habit| view! { <HabitRow habit=habit/> })
        .collect_view();
    view! {
        <div class="card card-pad habit-today-card">
            <div class="habit-today-head">
                <h3>
                    <span class="ico" inner_html=icons::svg("habits")></span>
                    "Abitudini di oggi"
                </h3>
                <span class="habit-today-count">{format!("{done}/{total}")}</span>
            </div>
            <div class="habit-today-list">{rows}</div>
            <div class="habit-today-foot">
                <button
                    type="button"
                    class="btn btn-ghost btn-xs"
                    on:click=move |_| ctx.navigate(Route::Habits)
                >
                    <Icon name="settings"/>
                    "Gestisci abitudini"
                </button>
            </div>
        </div>
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum RoadState {
    Done,
    Next,
    Urgent,
    Locked,
}

#[component]
fn Roadmap(actions: Vec<ActionProject>) -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let mut ordered = actions;
    ordered.sort_by_key(|action| action.priority_rank.unwrap_or(usize::MAX));
    let mut next_taken = false;
    let stops: Vec<_> = ordered
        .iter()
        .enumerate()
        .map(|(index, action)| {
            let state = if action.done_today {
                RoadState::Done
            } else if action.workable && !next_taken {
                next_taken = true;
                RoadState::Next
            } else if action.urgent {
                RoadState::Urgent
            } else {
                RoadState::Locked
            };
            let class = match state {
                RoadState::Done => "roadmap-stop done",
                RoadState::Next => "roadmap-stop next",
                RoadState::Urgent => "roadmap-stop urgent",
                RoadState::Locked => "roadmap-stop locked",
            };
            let is_last = index + 1 == ordered.len();
            let id = action.id.clone();
            let name = action.name.clone();
            let title_name = action.name.clone();
            let rank = action.priority_rank;
            view! {
                <div class=class>
                    <button
                        type="button"
                        class="roadmap-node"
                        title=move || {
                            format!(
                                "#{} · {}",
                                rank.unwrap_or(index + 1),
                                title_name
                            )
                        }
                        on:click=move |_| ctx.open_project_page(id.clone())
                    >
                        <span class="roadmap-dot"></span>
                        <span class="roadmap-name">{name}</span>
                    </button>
                    {(!is_last).then(|| view! { <span class="roadmap-line"></span> })}
                </div>
            }
        })
        .collect_view();
    view! {
        <div class="card roadmap-card">
            <div class="roadmap-head">
                <div class="roadmap-title">
                    <span class="ico" inner_html=icons::svg("compass")></span>
                    "Roadmap priorità"
                </div>
                <div class="roadmap-legend">
                    <span><i class="legend-dot next"></i>"Prossimo"</span>
                    <span><i class="legend-dot done"></i>"Fatto oggi"</span>
                    <span><i class="legend-dot urgent"></i>"Da riprendere"</span>
                    <span><i class="legend-dot"></i>"In coda"</span>
                </div>
            </div>
            <div class="roadmap-scroll">
                <div class="roadmap">{stops}</div>
            </div>
        </div>
    }
}

#[component]
fn FocusCard(action: ActionProject) -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let cta = cta_for(&action);
    let value = action.value();
    let done_today = action.done_today;
    let latest_days = action.days_since;
    let rank = action.priority_rank;
    let limit = action.daily_task_limit;
    let completed_today = action.completed_today_count;

    let outcome_part = action
        .active_objective_outcome
        .as_deref()
        .map(str::trim)
        .filter(|text| !text.is_empty())
        .map(|text| format!(" · {text}"))
        .unwrap_or_default();

    let objective_view = action.active_objective_goal.clone().map(|goal| {
        let goal = goal.trim().to_string();
        view! {
            <div class="focus-objective">
                "Obiettivo attivo: "
                <strong>{goal}</strong>
                {outcome_part}
            </div>
        }
    });

    let step_zone = if action.active_objective_empty {
        view! {
            <div class="focus-desc">
                "Questo obiettivo non ha ancora task: aggiungi il primo per iniziare a lavorarci e far salire il progetto."
            </div>
        }
        .into_any()
    } else if let Some(step) = action.next_step_text.clone() {
        let step = step.trim().to_string();
        view! {
            <div class="focus-step">
                <span class="focus-step-check" inner_html=icons::svg("check")></span>
                <div>
                    <div class="focus-step-label">"Prossimo passo"</div>
                    <div class="focus-step-text">{step}</div>
                </div>
            </div>
        }
        .into_any()
    } else if action.objective_complete && action.active_objective_id.is_some() {
        view! {
            <div class="focus-desc">
                "Tutti i task di questo obiettivo sono completati: chiudilo per sbloccare il prossimo e incassare +50 XP."
            </div>
        }
        .into_any()
    } else if action.all_objectives_done {
        view! {
            <div class="focus-desc">
                "Tutti gli obiettivi di questo progetto sono completati: archivialo per incassare il valore e +200 XP."
            </div>
        }
        .into_any()
    } else {
        view! {
            <div class="focus-desc">
                "Apri il progetto per definire il prossimo obiettivo e i relativi task."
            </div>
        }
        .into_any()
    };

    let project_id = action.id.clone();
    let project_name = action.name.clone();
    let value_label = if value > 0.0 {
        format!(" e sbloccherai {}.", format::fmt_money(value, false))
    } else {
        ".".to_string()
    };

    let primary: Option<AnyView> = match cta {
        Some(Cta::Step) => {
            let step_id = action.next_step_id.clone().unwrap_or_default();
            let pid = project_id.clone();
            let label = if done_today {
                "Prossimo step"
            } else {
                "Completa step"
            };
            Some(
                view! {
                    <button
                        type="button"
                        class="btn btn-primary btn-lg"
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
                        class="btn btn-success btn-lg"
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
                        class="btn btn-primary btn-lg"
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
                        class="btn btn-success btn-lg"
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
                    class="btn btn-outline btn-lg"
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

    let open_id = project_id.clone();
    let days_label = match latest_days {
        None => "Mai lavorato".to_string(),
        Some(0) => "Lavorato oggi".to_string(),
        Some(1) => "Ultimo lavoro ieri".to_string(),
        Some(days) => format!("Ultimo lavoro {days} giorni fa"),
    };

    view! {
        <div class="focus-card">
            <div class="focus-top">
                <span class="focus-kicker">
                    <span class="ico" inner_html=icons::svg("target")></span>
                    "Focus del giorno"
                </span>
                {(value > 0.0).then(|| view! {
                    <span class="focus-value">
                        <span class="ico" inner_html=icons::svg("dollar")></span>
                        {format::fmt_money(value, false)}
                    </span>
                })}
            </div>
            <h3>{action.name.clone()}</h3>
            {objective_view}
            {step_zone}
            <div class="focus-actions">
                {primary}
                <button
                    type="button"
                    class="btn btn-outline btn-lg"
                    on:click=move |_| ctx.open_project_page(open_id.clone())
                >
                    <Icon name="folder"/>
                    "Apri progetto"
                </button>
            </div>
            <div class="focus-meta">
                {rank.map(|rank| view! {
                    <span>
                        <span class="ico" inner_html=icons::svg("crown")></span>
                        {format!("Priorità #{rank}")}
                    </span>
                })}
                <span>
                    <span class="ico" inner_html=icons::svg("clock")></span>
                    {days_label}
                </span>
                {rank.map(|_| view! {
                    <span>
                        <span class="ico" inner_html=icons::svg("list")></span>
                        {if limit > 0 {
                            format!("{completed_today} / {limit} task oggi")
                        } else {
                            format!("{completed_today} task oggi · nessun limite")
                        }}
                    </span>
                })}
            </div>
            {(limit > 0).then(|| {
                let pct = ((completed_today as f64 / limit as f64) * 100.0).clamp(0.0, 100.0);
                view! {
                    <div class="focus-progress">
                        <div class="progress">
                            <span class="progress-bar" style=format!("width:{pct:.0}%")></span>
                        </div>
                        <div class="focus-progress-labels">
                            <span>"Task completati oggi"</span>
                            <span>{format!("{completed_today} / {limit}")}</span>
                        </div>
                    </div>
                }
            })}
        </div>
    }
}
