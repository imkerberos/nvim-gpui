use crate::app::{themed_titlebar_options, themed_window_decorations};
use crate::app::{AuxiliaryWindow, NvimGpui, WindowRuntime};
use gpui::{prelude::*, App, AppContext, Bounds, Entity, WindowBounds, WindowKind, WindowOptions};

mod about;
mod debug;
mod quit_confirmation;
mod settings;
mod startup_error;

pub(crate) use about::AboutWindow;
pub(crate) use debug::DebugWindow;
pub(crate) use quit_confirmation::quit_confirmation_dialog;
pub(crate) use settings::SettingsWindow;
pub(crate) use startup_error::startup_error_dialog;

pub(crate) fn dialog_overlay(id: &'static str, panel: impl IntoElement) -> gpui::Div {
    let backdrop = gpui::div()
        .id(id)
        .absolute()
        .left(gpui::px(0.0))
        .top(gpui::px(0.0))
        .w_full()
        .h_full()
        .bg(gpui::rgba(0x00000099))
        .on_any_mouse_down(|_, window, cx| {
            window.prevent_default();
            cx.stop_propagation();
        });

    gpui::div()
        .absolute()
        .left(gpui::px(0.0))
        .top(gpui::px(0.0))
        .w_full()
        .h_full()
        .flex()
        .items_center()
        .justify_center()
        .child(backdrop)
        .child(panel)
}

// Several clicks or RPC requests can arrive before open_window resolves.
fn open_auxiliary<V: Render + 'static>(
    source: Entity<NvimGpui>,
    cx: &mut App,
    slot: fn(&mut WindowRuntime) -> &mut AuxiliaryWindow,
    options: WindowOptions,
    build: impl FnOnce(&mut gpui::Window, &mut App) -> Entity<V> + 'static,
) {
    let state = source.update(cx, |view, _| *slot(&mut view.window));
    match state {
        AuxiliaryWindow::Opening => return,
        AuxiliaryWindow::Open(handle)
            if handle
                .update(cx, |_, window, _| window.activate_window())
                .is_ok() =>
        {
            return
        }
        _ => {}
    }
    source.update(cx, |view, _| {
        *slot(&mut view.window) = AuxiliaryWindow::Opening
    });
    let opening = cx.open_window(options, build);
    cx.spawn(async move |cx| {
        let state = match opening.await {
            Ok(handle) => AuxiliaryWindow::Open(handle.into()),
            Err(error) => {
                log::error!("failed to open auxiliary window: {error:#}");
                AuxiliaryWindow::Closed
            }
        };
        source.update(cx, |view, _| *slot(&mut view.window) = state);
    })
    .detach();
}

pub(crate) fn open_settings_window(source: Entity<NvimGpui>, cx: &mut App) {
    let bounds = Bounds::centered(None, gpui::size(gpui::px(720.0), gpui::px(560.0)), cx);
    let settings_source = source.clone();
    open_auxiliary(
        source,
        cx,
        |window| &mut window.settings_window,
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            titlebar: Some(themed_titlebar_options("nvim-gpui settings")),
            window_decorations: themed_window_decorations(),
            kind: WindowKind::Floating,
            is_resizable: true,
            window_min_size: Some(gpui::size(gpui::px(560.0), gpui::px(420.0))),
            ..Default::default()
        },
        move |_, cx| cx.new(|cx| SettingsWindow::new(settings_source, cx)),
    );
}

pub(crate) fn open_about_window(source: Entity<NvimGpui>, cx: &mut App) {
    let bounds = Bounds::centered(None, gpui::size(gpui::px(440.0), gpui::px(320.0)), cx);
    open_auxiliary(
        source,
        cx,
        |window| &mut window.about_window,
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            titlebar: Some(themed_titlebar_options("About nvim-gpui")),
            window_decorations: themed_window_decorations(),
            kind: WindowKind::Floating,
            is_resizable: false,
            ..Default::default()
        },
        |_, cx| cx.new(|_| AboutWindow),
    );
}
