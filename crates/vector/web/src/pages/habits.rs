//! Habits page: consistency heatmap and habit management.

use crate::api::{self, HabitsData};
use crate::components::Icon;
use crate::format;
use crate::icons;
use crate::state::{AppCtx, ConfirmAction, ConfirmTone, HabitSel, HabitViewKind, Modal, ToastKind};
use leptos::prelude::*;
use leptos::task::spawn_local;

fn shift_period(ctx: AppCtx, data: RwSignal<Option<HabitsData>>, forward: bool) {
    let Some(current) = data.get_untracked() else {
        return;
    };
    let mut sel = ctx.habit_sel.get_untracked();
    match current.view.as_str() {
        "year" => {
            sel.view = HabitViewKind::Year;
            sel.year = if forward {
                current.next_year
            } else {
                current.prev_year
            };
            sel.month = None;
            sel.week = None;
        }
        "month" => {
            sel.view = HabitViewKind::Month;
            sel.month = if forward {
                current.next_month.clone()
            } else {
                current.prev_month.clone()
            };
            sel.year = None;
            sel.week = None;
        }
        _ => {
            sel.view = HabitViewKind::Week;
            sel.week = if forward {
                current.next_week.clone()
            } else {
                current.prev_week.clone()
            };
            sel.year = None;
            sel.month = None;
        }
    }
    ctx.habit_sel.set(sel);
}

fn period_label(data: &HabitsData, sel: &HabitSel) -> String {
    match data.view.as_str() {
        "year" => data.year.unwrap_or_else(format::current_year).to_string(),
        "month" => format::month_label(
            data.year.unwrap_or_else(format::current_year),
            data.month.unwrap_or(1),
        ),
        _ => {
            let week = sel.week.clone().unwrap_or_else(format::today_iso);
            format::fmt_week_label(&week)
        }
    }
}

#[component]
pub fn HabitsPage() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let data = RwSignal::new(None::<HabitsData>);

    Effect::new(move |_| {
        let _ = ctx.habits_tick.get();
        let sel = ctx.habit_sel.get();
        if ctx.token.get_untracked().is_empty() {
            return;
        }
        spawn_local(async move {
            let result = api::fetch_habits(
                sel.view.as_str(),
                sel.year,
                sel.month.as_deref(),
                sel.week.as_deref(),
            )
            .await;
            match result {
                Ok(value) => data.set(Some(value)),
                Err(error) => ctx.handle_error(error),
            }
        });
    });

    let view_buttons = [
        (HabitViewKind::Year, "Anno"),
        (HabitViewKind::Month, "Mese"),
        (HabitViewKind::Week, "Settimana"),
    ]
    .into_iter()
    .map(|(kind, label)| {
        view! {
            <button
                type="button"
                role="tab"
                aria-selected=move || (ctx.habit_sel.get().view == kind).to_string()
                class=move || {
                    format!(
                        "segmented-btn{}",
                        if ctx.habit_sel.get().view == kind { " active" } else { "" }
                    )
                }
                on:click=move |_| {
                    ctx.habit_sel.set(HabitSel {
                        view: kind,
                        year: None,
                        month: None,
                        week: None,
                    });
                }
            >
                {label}
            </button>
        }
    })
    .collect_view();

    let new_name = RwSignal::new(String::new());
    let adding = RwSignal::new(false);
    let add_submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        if adding.get_untracked() {
            return;
        }
        let name = new_name.get_untracked().trim().to_string();
        if name.is_empty() {
            ctx.toast("Nome abitudine mancante.", ToastKind::Error);
            return;
        }
        adding.set(true);
        spawn_local(async move {
            let result = api::add_habit(&name).await;
            adding.set(false);
            match result {
                Ok(_) => {
                    new_name.set(String::new());
                    ctx.toast("Abitudine aggiunta.", ToastKind::Success);
                    ctx.refresh_home();
                    ctx.reload_habits();
                }
                Err(error) => ctx.handle_error(error),
            }
        });
    };

    let manage_rows = move || match ctx.home.get() {
        None => view! {
            <div class="skeleton" style="height:52px;margin-bottom:8px"></div>
            <div class="skeleton" style="height:52px;margin-bottom:8px"></div>
            <div class="skeleton" style="height:52px"></div>
        }
        .into_any(),
        Some(home) => {
            let rows = home
                .habits_status
                .into_iter()
                .map(|habit| {
                    let system = api::is_system_habit(&habit.id);
                    let description = if system {
                        api::system_habit_subtitle(&habit.id).to_string()
                    } else {
                        "Abitudine personale · +5 XP quando la completi".to_string()
                    };
                    let id = habit.id.clone();
                    let name = habit.name.clone();
                    let edit = {
                        let id = id.clone();
                        let name = name.clone();
                        move |_| {
                            ctx.open_modal(Modal::Habit {
                                habit_id: Some(id.clone()),
                                name: name.clone(),
                            });
                        }
                    };
                    let delete = {
                        let id = id.clone();
                        let name = name.clone();
                        move |_| {
                            ctx.confirm(
                                "Eliminare l'abitudine?",
                                format!("\"{name}\" verrà eliminata definitivamente."),
                                "Elimina abitudine",
                                ConfirmTone::Danger,
                                ConfirmAction::DeleteHabit(id.clone()),
                            );
                        }
                    };
                    let icon_name = if system { "sparkles" } else { "habits" };
                    let icon_class = if system {
                        "habit-manage-icon auto"
                    } else {
                        "habit-manage-icon"
                    };
                    view! {
                        <div class="habit-manage-row">
                            <span class=icon_class inner_html=icons::svg(icon_name)></span>
                            <div class="habit-manage-info">
                                <div class="habit-manage-name">
                                    {name.clone()}
                                    {system.then(|| view! {
                                        <span class="badge badge-auto" style="margin-left:8px">
                                            <Icon name="sparkles"/>
                                            "Auto"
                                        </span>
                                    })}
                                </div>
                                <div class="habit-manage-desc">{description}</div>
                            </div>
                            {(!system).then(|| view! {
                                <div class="row">
                                    <button
                                        type="button"
                                        class="btn btn-icon btn-xs btn-ghost"
                                        title="Modifica abitudine"
                                        aria-label="Modifica abitudine"
                                        on:click=edit
                                    >
                                        <Icon name="edit"/>
                                    </button>
                                    <button
                                        type="button"
                                        class="btn btn-icon btn-xs btn-ghost"
                                        title="Elimina abitudine"
                                        aria-label="Elimina abitudine"
                                        on:click=delete
                                    >
                                        <Icon name="trash"/>
                                    </button>
                                </div>
                            })}
                        </div>
                    }
                })
                .collect_view();
            view! { <div class="habit-manage-list">{rows}</div> }.into_any()
        }
    };

    view! {
        <div>
            <div class="page-heading">
                <div>
                    <h2>"Abitudini"</h2>
                    <p>"Osserva la tua costanza nel tempo e gestisci le abitudini personali. Le due abitudini automatiche sono calcolate dai tuoi progetti."</p>
                </div>
                <div class="page-heading-actions">
                    <span class="badge badge-auto badge-lg">
                        <Icon name="sparkles"/>
                        "2 automatiche incluse"
                    </span>
                </div>
            </div>

            <div class="card habit-grid-card">
                <div class="habit-toolbar">
                    <div class="habit-toolbar-left">
                        <div class="roadmap-title">
                            <span class="ico" inner_html=icons::svg("calendar")></span>
                            "Costanza nel tempo"
                        </div>
                        <div class="habit-nav">
                            <button
                                type="button"
                                class="habit-nav-btn"
                                title="Periodo precedente"
                                aria-label="Periodo precedente"
                                disabled=move || data.get().is_none()
                                on:click=move |_| shift_period(ctx, data, false)
                            >
                                <Icon name="chevronLeft"/>
                            </button>
                            <span class="habit-nav-label">
                                {move || {
                                    data.get()
                                        .map(|current| {
                                            period_label(&current, &ctx.habit_sel.get_untracked())
                                        })
                                        .unwrap_or_else(|| "—".to_string())
                                }}
                            </span>
                            <button
                                type="button"
                                class="habit-nav-btn"
                                title="Periodo successivo"
                                aria-label="Periodo successivo"
                                disabled=move || data.get().is_none()
                                on:click=move |_| shift_period(ctx, data, true)
                            >
                                <Icon name="chevronRight"/>
                            </button>
                        </div>
                    </div>
                    <div class="segmented" role="tablist" aria-label="Vista abitudini">
                        {view_buttons}
                    </div>
                </div>

                {move || match data.get() {
                    None => view! {
                        <div class="card-pad">
                            <div class="skeleton" style="height:240px;border-radius:14px"></div>
                        </div>
                    }
                    .into_any(),
                    Some(current) => {
                        let headers = current
                            .columns
                            .iter()
                            .map(|column| {
                                view! {
                                    <div class="heat-col-head" title=column.label.clone()>
                                        {column.label.clone()}
                                    </div>
                                }
                            })
                            .collect_view();
                        let rows = current
                            .rows
                            .iter()
                            .enumerate()
                            .map(|(row_index, row)| {
                                let cells = row
                                    .cells
                                    .iter()
                                    .enumerate()
                                    .map(|(cell_index, cell)| {
                                        let level = cell.level.clamp(0, 4);
                                        view! {
                                            <div
                                                class=format!("heat-cell lvl-{level}")
                                                title=cell.title.clone()
                                                style=format!(
                                                    "--i:{}",
                                                    (cell_index + row_index).min(40)
                                                )
                                            ></div>
                                        }
                                    })
                                    .collect_view();
                                view! {
                                    <div class="heat-row">
                                        <div class="heat-label" title=row.habit.name.clone()>
                                            {row.habit.name.clone()}
                                        </div>
                                        {cells}
                                    </div>
                                }
                            })
                            .collect_view();
                        view! {
                            <div class="heat-wrap">
                                <div class="heat-grid">
                                    <div class="heat-row head">
                                        <div class="heat-label">"Abitudine"</div>
                                        {headers}
                                    </div>
                                    {rows}
                                </div>
                            </div>
                            <div class="heat-legend">
                                <span>"Meno"</span>
                                <i></i>
                                <i class="lvl-1"></i>
                                <i class="lvl-2"></i>
                                <i class="lvl-3"></i>
                                <i class="lvl-4"></i>
                                <span>"Più"</span>
                            </div>
                        }
                        .into_any()
                    }
                }}
            </div>

            <div class="card card-pad habit-manage-card">
                <div class="roadmap-title">
                    <span class="ico" inner_html=icons::svg("sprout")></span>
                    "Gestisci abitudini"
                </div>
                <div class="card-sub" style="margin-bottom:16px">
                    "Le abitudini automatiche non si modificano. Aggiungi le tue abitudini personali: ogni check vale +5 XP."
                </div>
                <form class="habit-add-form" on:submit=add_submit>
                    <input
                        class="input"
                        type="text"
                        placeholder="Nuova abitudine (es. Leggere 20 minuti)…"
                        aria-label="Nome nuova abitudine"
                        prop:value=move || new_name.get()
                        on:input=move |ev| new_name.set(event_target_value(&ev))
                    />
                    <button
                        type="submit"
                        class="btn btn-primary"
                        disabled=move || adding.get()
                    >
                        {move || if adding.get() {
                            view! {
                                <span class="ico spin" inner_html=icons::svg("refresh")></span>
                                "Aggiungo…"
                            }
                            .into_any()
                        } else {
                            view! {
                                <Icon name="plus"/>
                                "Aggiungi"
                            }
                            .into_any()
                        }}
                    </button>
                </form>
                {manage_rows}
            </div>
        </div>
    }
}
