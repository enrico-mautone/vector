//! Leptos/WASM entry point for Vector.

mod actions;
mod api;
mod app;
mod components;
mod effects;
mod format;
mod icons;
mod modals;
mod pages;
mod state;

use leptos::prelude::*;
use state::{apply_theme_dom, AppCtx, Route};
use wasm_bindgen::closure::Closure;
use wasm_bindgen::JsCast;
use web_sys::{window, Event, KeyboardEvent};

fn main() {
    console_error_panic_hook::set_once();
    let ctx = AppCtx::new();
    leptos::mount::mount_to_body(move || {
        provide_context(ctx);
        app::App()
    });
    effects::remove_boot_screen();

    if let Some(win) = window() {
        let key_ctx = ctx;
        let key_closure = Closure::<dyn FnMut(KeyboardEvent)>::new(move |ev: KeyboardEvent| {
            if ev.key() == "Escape" {
                if key_ctx.modal.get_untracked().is_some() {
                    key_ctx.close_modal();
                } else if key_ctx.sidebar_open.get_untracked() {
                    key_ctx.sidebar_open.set(false);
                }
            }
        });
        let _ =
            win.add_event_listener_with_callback("keydown", key_closure.as_ref().unchecked_ref());
        key_closure.forget();

        let pop_ctx = ctx;
        let pop_closure = Closure::<dyn FnMut(Event)>::new(move |_ev: Event| {
            pop_ctx.route.set(Route::from_path(&format::current_path()));
            pop_ctx.sidebar_open.set(false);
        });
        let _ =
            win.add_event_listener_with_callback("popstate", pop_closure.as_ref().unchecked_ref());
        pop_closure.forget();

        if let Some(media) = win
            .match_media("(prefers-color-scheme: dark)")
            .ok()
            .flatten()
        {
            let theme_ctx = ctx;
            let theme_closure = Closure::<dyn FnMut(Event)>::new(move |_ev: Event| {
                if theme_ctx.theme_pref.get_untracked() == "system" {
                    apply_theme_dom("system");
                }
            });
            let _ = media
                .add_event_listener_with_callback("change", theme_closure.as_ref().unchecked_ref());
            theme_closure.forget();
        }
    }
}
