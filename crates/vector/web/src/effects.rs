//! Small visual effects executed against the DOM.

use gloo_timers::future::TimeoutFuture;
use leptos::task::spawn_local;
use web_sys::{window, Element};

const COLORS: [&str; 6] = [
    "#6366f1", "#8b5cf6", "#ec4899", "#f59e0b", "#10b981", "#38bdf8",
];

/// Launches a short confetti shower above the whole page.
pub fn confetti(count: usize) {
    let Some(window) = window() else { return };
    let reduced = window
        .match_media("(prefers-reduced-motion: reduce)")
        .ok()
        .flatten()
        .map(|query| query.matches())
        .unwrap_or(false);
    if reduced {
        return;
    }
    let Some(document) = window.document() else {
        return;
    };
    let Ok(layer) = document.create_element("div") else {
        return;
    };
    layer.set_class_name("confetti-layer");
    let Some(body) = document.body() else { return };
    let _ = body.append_child(&layer);

    let width = window
        .inner_width()
        .ok()
        .and_then(|v| v.as_f64())
        .unwrap_or(1200.0);
    for index in 0..count {
        let Ok(piece) = document.create_element("i") else {
            continue;
        };
        let _ = piece.set_attribute("class", "confetti-piece");
        let left = js_sys::Math::random() * width;
        let duration = 1.7 + js_sys::Math::random() * 1.4;
        let delay = js_sys::Math::random() * 0.25;
        let drift = (js_sys::Math::random() - 0.5) * 260.0;
        let color = COLORS[index % COLORS.len()];
        let radius = if index % 3 == 0 { "50%" } else { "2px" };
        let style = format!(
            "left:{left:.1}px;background:{color};border-radius:{radius};--drift:{drift:.1}px;animation-duration:{duration:.2}s;animation-delay:{delay:.2}s;"
        );
        let _ = piece.set_attribute("style", &style);
        let _ = layer.append_child(&piece);
    }

    spawn_local(async move {
        TimeoutFuture::new(3400).await;
        remove_element(layer);
    });
}

/// Removes an element from the DOM if it is still attached.
pub fn remove_element(element: Element) {
    element.remove();
}

/// Removes the static boot splash once the app is mounted.
pub fn remove_boot_screen() {
    if let Some(document) = window().and_then(|window| window.document()) {
        if let Some(boot) = document.get_element_by_id("boot-screen") {
            boot.remove();
        }
    }
}
