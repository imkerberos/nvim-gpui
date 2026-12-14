use super::{
    initial_window_size_for_grid, NvimGpui, DEBUG_WINDOW_HEIGHT, DEFAULT_GRID_HEIGHT,
    DEFAULT_GRID_WIDTH, DEFAULT_WINDOW_TITLE, LOGO_ASSET, MD_ICON_ARROW_DROP_DOWN_ASSET,
    MD_ICON_ARROW_DROP_UP_ASSET, MD_ICON_CLOSE_ASSET, MIN_WINDOW_HEIGHT, MIN_WINDOW_WIDTH,
    WINDOW_CONTROL_CLOSE_ASSET, WINDOW_CONTROL_MAXIMIZE_ASSET, WINDOW_CONTROL_MINIMIZE_ASSET,
    WINDOW_CONTROL_RESTORE_ASSET,
};
use crate::app::{themed_titlebar_options, themed_window_decorations};
use crate::gui::DebugWindow;
use crate::{
    nvim::{self, ConnectionSpec},
    platform, settings, CliOptions, NvimConnection,
};
use gpui::{
    point, px, size, App, AppContext, AssetSource, Bounds, Entity, SharedString, WindowBounds,
    WindowKind, WindowOptions,
};
use std::{
    borrow::Cow,
    cell::{Cell, RefCell},
    ffi::OsString,
    rc::Rc,
};

struct AppAssets;

impl AssetSource for AppAssets {
    fn load(&self, path: &str) -> gpui::Result<Option<Cow<'static, [u8]>>> {
        let asset: &'static [u8] = match path {
            LOGO_ASSET => include_bytes!("../../assets/icons/neovim-gpui.png"),
            WINDOW_CONTROL_MINIMIZE_ASSET => {
                include_bytes!("../../assets/icons/window-controls/minimize.svg")
            }
            WINDOW_CONTROL_MAXIMIZE_ASSET => {
                include_bytes!("../../assets/icons/window-controls/maximize.svg")
            }
            WINDOW_CONTROL_RESTORE_ASSET => {
                include_bytes!("../../assets/icons/window-controls/restore.svg")
            }
            WINDOW_CONTROL_CLOSE_ASSET => {
                include_bytes!("../../assets/icons/window-controls/close.svg")
            }
            MD_ICON_ARROW_DROP_DOWN_ASSET => md_icons::outlined::ICON_ARROW_DROP_DOWN.as_bytes(),
            MD_ICON_ARROW_DROP_UP_ASSET => md_icons::outlined::ICON_ARROW_DROP_UP.as_bytes(),
            MD_ICON_CLOSE_ASSET => md_icons::outlined::ICON_CLOSE.as_bytes(),
            _ => return Ok(None),
        };
        Ok(Some(Cow::Borrowed(asset)))
    }

    fn list(&self, _path: &str) -> gpui::Result<Vec<SharedString>> {
        Ok(Vec::new())
    }
}

pub(crate) fn run(
    options: CliOptions,
    app_settings: settings::Settings,
    logger: Option<flexi_logger::LoggerHandle>,
) -> bool {
    let startup_maximized = app_settings.startup_maximized;
    crate::app::set_themed_titlebar_enabled(app_settings.show_titlebar);
    log::debug!(
        target: "nvim_gpui::startup",
        "loaded settings: nerd_font={}, fallback_mode={}, startup_maximized={}, quit_on_window_close={}, allow_multiple_instances={}, log_level={}, image_cache_size_mb={}",
        app_settings.nerd_font.key(),
        app_settings.fallback_mode.key(),
        app_settings.startup_maximized,
        app_settings.quit_on_window_close,
        app_settings.allow_multiple_instances,
        app_settings.log_level.key(),
        app_settings.image_cache_size_mb
    );
    let connection = match options.connection {
        NvimConnection::Embed => {
            let nvim_command = options
                .nvim_command
                .or_else(nvim::configured_nvim_command)
                .unwrap_or_else(|| OsString::from("nvim"));
            ConnectionSpec::Embedded {
                command: nvim_command,
                args: options.nvim_args,
            }
        }
        NvimConnection::Remote(address) => ConnectionSpec::Remote {
            address,
            connect_timeout: options.connect_timeout,
        },
    };
    let show_debug_window = options.debug_window;
    let reopen_view = Rc::new(RefCell::new(None));
    let reopen_view_for_handler = reopen_view.clone();
    let (open_urls_tx, open_urls_rx) = async_channel::unbounded();

    log::info!(target: "nvim_gpui::startup", "starting GPUI application");
    let application = crate::startup_diagnostics::run_with_diagnostics(|| {
        gpui_platform::application().with_assets(AppAssets)
    });
    application.on_reopen(move |cx| {
        let Some(view) = reopen_view_for_handler.borrow().clone() else {
            return;
        };
        cx.spawn(async move |cx| {
            if let Err(error) = open_main_window(view, startup_maximized, cx).await {
                log::error!(target: "nvim_gpui::startup", "failed to reopen main window: {error:#}");
            }
        }).detach();
    });
    application.on_open_urls(move |urls| {
        let count = urls.len();
        if let Err(error) = open_urls_tx.try_send(urls) {
            log::warn!(
                target: "nvim_gpui::startup",
                "could not queue {} file-open URL(s): {error}",
                count
            );
        } else {
            log::info!(target: "nvim_gpui::startup", "received {} file-open URL(s)", count);
        }
    });
    let started = Rc::new(Cell::new(false));
    let launched = started.clone();
    crate::startup_diagnostics::run_with_diagnostics(|| {
        application.run(move |cx: &mut App| {
            let nerd_font_registered = match platform::register_bundled_fonts(cx) {
                Ok(()) => true,
                Err(error) => {
                    log::error!(target: "nvim_gpui::startup", "bundled font registration failed: {error}");
                    eprintln!("[font] {error}");
                    false
                }
            };
            if let Err(error) = platform::install_dock_icon() {
                log::warn!(target: "nvim_gpui::startup", "dock icon installation failed: {error}");
                eprintln!("[platform] {error}");
            }

            let nvim_view = cx.new(|cx| {
                NvimGpui::new(
                    connection,
                    cx,
                    nerd_font_registered,
                    app_settings,
                    startup_maximized,
                    logger,
                )
            });
            nvim_view.update(cx, |view, cx| {
                view.start_open_urls_task(open_urls_rx, cx);
                view.start_update_check_if_due(cx);
            });
            *reopen_view.borrow_mut() = Some(nvim_view.clone());

            cx.spawn(async move |cx| {
                if let Err(error) = open_main_window(nvim_view.clone(), startup_maximized, cx).await {
                    let message = format!("failed to open main window: {error:#}");
                    crate::startup_diagnostics::report_failure(&message);
                    cx.update(|cx| cx.quit());
                    return;
                }

                launched.set(true);
                if show_debug_window {
                    if let Err(error) = open_debug_window(nvim_view, cx).await {
                        log::error!("failed to open debug window: {error:#}");
                    }
                }
            }).detach();
        });
    });
    started.get()
}

async fn open_debug_window(
    nvim_view: Entity<NvimGpui>,
    cx: &mut gpui::AsyncApp,
) -> gpui::Result<()> {
    let main_bounds = cx.update(|cx| {
        Bounds::centered(
            None,
            initial_window_size_for_grid(DEFAULT_GRID_WIDTH, DEFAULT_GRID_HEIGHT),
            cx,
        )
    });
    let debug_height = px(DEBUG_WINDOW_HEIGHT);
    let debug_y = if main_bounds.origin.y > debug_height + px(8.0) {
        main_bounds.origin.y - debug_height - px(8.0)
    } else {
        px(8.0)
    };
    let debug_bounds = Bounds::new(
        point(main_bounds.origin.x, debug_y),
        size(main_bounds.size.width, debug_height),
    );

    cx.open_window(
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(debug_bounds)),
            titlebar: Some(themed_titlebar_options("nvim-gpui debug")),
            window_decorations: themed_window_decorations(),
            kind: WindowKind::Floating,
            focus: false,
            is_resizable: false,
            ..Default::default()
        },
        move |_, cx| cx.new(|cx| DebugWindow::new(nvim_view, cx)),
    )
    .await?;
    Ok(())
}

async fn open_main_window(
    nvim_view: Entity<NvimGpui>,
    startup_maximized: bool,
    cx: &mut gpui::AsyncApp,
) -> gpui::Result<()> {
    let bounds = cx.update(|cx| {
        Bounds::centered(
            None,
            initial_window_size_for_grid(DEFAULT_GRID_WIDTH, DEFAULT_GRID_HEIGHT),
            cx,
        )
    });
    let close_guard_view = nvim_view.downgrade();
    let main_window = cx
        .open_window(
            WindowOptions {
                window_bounds: Some(if startup_maximized {
                    WindowBounds::Maximized(bounds)
                } else {
                    WindowBounds::Windowed(bounds)
                }),
                titlebar: Some(themed_titlebar_options(DEFAULT_WINDOW_TITLE)),
                window_decorations: themed_window_decorations(),
                #[cfg(target_os = "linux")]
                app_id: Some("nvim-gpui".to_owned()),
                is_resizable: true,
                window_min_size: Some(size(px(MIN_WINDOW_WIDTH), px(MIN_WINDOW_HEIGHT))),
                ..Default::default()
            },
            move |_, _| nvim_view,
        )
        .await?;

    main_window.update(cx, move |view, window, cx| {
        window.on_window_should_close(cx, move |_, cx| {
            let should_close = close_guard_view
                .upgrade()
                .map(|view| view.update(cx, |view, cx| view.request_window_close(cx)))
                .unwrap_or(true);
            if should_close {
                cx.quit();
            }
            should_close
        });
        view.window.window_bounds_subscription = Some(
            cx.observe_window_bounds(window, |view, window, cx| view.sync_nvim_size(window, cx)),
        );
        view.sync_nvim_size(window, cx);
        if let Some(focus_handle) = view.window.focus_handle.as_ref() {
            window.focus(focus_handle, cx);
        }
    })?;

    log::info!(target: "nvim_gpui::startup", "main window opened");
    cx.update(|cx| cx.activate(true));
    Ok(())
}
