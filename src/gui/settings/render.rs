use super::*;
use gpui::Render;

impl Render for SettingsWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.ensure_rime_path_blur_subscriptions(window, cx);
        let (current, save_error, cli_install_error) = self.source.read(cx).app.settings_snapshot();
        let cli_available = helper::is_available_in_path();

        let mut font_size_options = div().w_full().flex().flex_col();
        for font_size in settings::FONT_SIZE_OPTIONS {
            let font_size = *font_size;
            font_size_options = font_size_options.child(combo_option(
                ("settings-font-size", font_size),
                format!("{font_size} px"),
                current.font_size == font_size,
                cx.listener(move |this, _, _, cx| {
                    this.apply_setting(move |settings| settings.font_size = font_size, cx);
                }),
            ));
        }
        let font_size_options = combo_box(
            "settings-font-size-combo",
            format!("{} px", current.font_size),
            self.open_combo == Some(SettingsCombo::FontSize),
            font_size_options,
            cx.listener(|this, _, _, cx| this.toggle_combo(SettingsCombo::FontSize, cx)),
        );

        let monospace_families = self.monospace_families.as_deref();
        let unicode_families = self.unicode_families.as_deref();
        let default_guifont = monospace_families.and_then(|families| families.first());
        let default_guifontwide = unicode_families.and_then(|families| families.first());

        let guifont_editor = self.font_chain_editor(
            FontChainField::GuiFont,
            &current.guifont,
            default_guifont.map(String::as_str),
            monospace_families,
            cx,
        );
        let guifontwide_editor = self.font_chain_editor(
            FontChainField::GuiFontWide,
            &current.guifontwide,
            default_guifontwide.map(String::as_str),
            unicode_families,
            cx,
        );

        let mut nerd_font_options = div().w_full().flex().flex_col();
        for (id, choice) in [
            ("settings-nerd-symbols", settings::NerdFontChoice::Symbols),
            (
                "settings-nerd-symbols-mono",
                settings::NerdFontChoice::SymbolsMono,
            ),
        ] {
            nerd_font_options = nerd_font_options.child(combo_option(
                id,
                choice.label(),
                current.nerd_font == choice,
                cx.listener(move |this, _, _, cx| {
                    this.apply_setting(|settings| settings.nerd_font = choice, cx);
                }),
            ));
        }
        let nerd_font_options = combo_box(
            "settings-nerd-font-combo",
            current.nerd_font.label(),
            self.open_combo == Some(SettingsCombo::NerdFont),
            nerd_font_options,
            cx.listener(|this, _, _, cx| this.toggle_combo(SettingsCombo::NerdFont, cx)),
        );

        let mut fallback_options = div().w_full().flex().flex_col();
        for (id, mode) in [
            ("settings-fallback-none", settings::FallbackMode::None),
            ("settings-fallback-auto", settings::FallbackMode::Auto),
            ("settings-fallback-force", settings::FallbackMode::Force),
        ] {
            fallback_options = fallback_options.child(combo_option(
                id,
                mode.label(),
                current.fallback_mode == mode,
                cx.listener(move |this, _, _, cx| {
                    this.apply_setting(|settings| settings.fallback_mode = mode, cx);
                }),
            ));
        }
        let fallback_options = combo_box(
            "settings-fallback-combo",
            current.fallback_mode.label(),
            self.open_combo == Some(SettingsCombo::FallbackMode),
            fallback_options,
            cx.listener(|this, _, _, cx| this.toggle_combo(SettingsCombo::FallbackMode, cx)),
        );

        let mut cursor_animation_options = div().w_full().flex().flex_col();
        cursor_animation_options = cursor_animation_options.child(combo_option(
            "settings-cursor-animation-on",
            "On",
            current.cursor_animation,
            cx.listener(|this, _, _, cx| {
                this.apply_setting(|settings| settings.cursor_animation = true, cx);
            }),
        ));
        cursor_animation_options = cursor_animation_options.child(combo_option(
            "settings-cursor-animation-off",
            "Off",
            !current.cursor_animation,
            cx.listener(|this, _, _, cx| {
                this.apply_setting(|settings| settings.cursor_animation = false, cx);
            }),
        ));
        let cursor_animation_options = combo_box(
            "settings-cursor-animation-combo",
            if current.cursor_animation {
                "On"
            } else {
                "Off"
            },
            self.open_combo == Some(SettingsCombo::CursorAnimation),
            cursor_animation_options,
            cx.listener(|this, _, _, cx| this.toggle_combo(SettingsCombo::CursorAnimation, cx)),
        );

        let mut scrolling_animation_options = div().w_full().flex().flex_col();
        scrolling_animation_options = scrolling_animation_options.child(combo_option(
            "settings-scrolling-animation-on",
            "On",
            current.scrolling_animation,
            cx.listener(|this, _, _, cx| {
                this.apply_setting(|settings| settings.scrolling_animation = true, cx);
            }),
        ));
        scrolling_animation_options = scrolling_animation_options.child(combo_option(
            "settings-scrolling-animation-off",
            "Off",
            !current.scrolling_animation,
            cx.listener(|this, _, _, cx| {
                this.apply_setting(|settings| settings.scrolling_animation = false, cx);
            }),
        ));
        let scrolling_animation_options = combo_box(
            "settings-scrolling-animation-combo",
            if current.scrolling_animation {
                "On"
            } else {
                "Off"
            },
            self.open_combo == Some(SettingsCombo::ScrollingAnimation),
            scrolling_animation_options,
            cx.listener(|this, _, _, cx| this.toggle_combo(SettingsCombo::ScrollingAnimation, cx)),
        );

        let mut cache_options = div().w_full().flex().flex_col();
        for megabytes in settings::IMAGE_CACHE_SIZE_OPTIONS_MB {
            let label = format!("{megabytes} MB");
            cache_options = cache_options.child(combo_option(
                ("settings-cache", *megabytes),
                label,
                current.image_cache_size_mb == *megabytes,
                cx.listener(move |this, _, _, cx| {
                    this.apply_setting(|settings| settings.image_cache_size_mb = *megabytes, cx);
                }),
            ));
        }
        let cache_options = combo_box(
            "settings-cache-combo",
            format!("{} MB", current.image_cache_size_mb),
            self.open_combo == Some(SettingsCombo::ImageCacheSize),
            cache_options,
            cx.listener(|this, _, _, cx| this.toggle_combo(SettingsCombo::ImageCacheSize, cx)),
        );

        let mut ime_backend_options = div().w_full().flex().flex_col();
        for (id, backend) in [
            ("settings-ime-system", settings::ImeBackend::System),
            ("settings-ime-rime", settings::ImeBackend::Rime),
        ] {
            ime_backend_options = ime_backend_options.child(combo_option(
                id,
                backend.label(),
                current.ime_backend == backend,
                cx.listener(move |this, _, _, cx| {
                    this.apply_setting(|settings| settings.ime_backend = backend, cx);
                }),
            ));
        }
        let ime_backend_combo = combo_box(
            "settings-ime-backend-combo",
            current.ime_backend.label(),
            self.open_combo == Some(SettingsCombo::ImeBackend),
            ime_backend_options,
            cx.listener(|this, _, _, cx| this.toggle_combo(SettingsCombo::ImeBackend, cx)),
        );

        let mut rime_layout_options = div().w_full().flex().flex_col();
        for (id, layout) in [
            (
                "settings-rime-layout-vertical",
                settings::RimeCandidateLayout::Vertical,
            ),
            (
                "settings-rime-layout-horizontal",
                settings::RimeCandidateLayout::Horizontal,
            ),
        ] {
            rime_layout_options = rime_layout_options.child(combo_option(
                id,
                layout.label(),
                current.rime_candidate_layout == layout,
                cx.listener(move |this, _, _, cx| {
                    this.apply_setting(|settings| settings.rime_candidate_layout = layout, cx);
                }),
            ));
        }
        let rime_layout_combo = combo_box(
            "settings-rime-layout-combo",
            current.rime_candidate_layout.label(),
            self.open_combo == Some(SettingsCombo::RimeCandidateLayout),
            rime_layout_options,
            cx.listener(|this, _, _, cx| this.toggle_combo(SettingsCombo::RimeCandidateLayout, cx)),
        );

        let paste_shortcut_label: SharedString = if self.recording_paste_shortcut {
            "Press a key combination…".into()
        } else {
            current.paste_shortcut.label().into()
        };
        let paste_shortcut_focus_handle = self.paste_shortcut_focus_handle.clone();
        let paste_shortcut_input = div()
            .id("settings-paste-shortcut-input")
            .w_full()
            .h(px(36.0))
            .flex()
            .items_center()
            .px_3()
            .rounded_sm()
            .border_1()
            .border_color(rgb(if self.recording_paste_shortcut {
                ACCENT
            } else {
                SURFACE_BRIGHT
            }))
            .bg(rgb(SURFACE))
            .track_focus(&paste_shortcut_focus_handle)
            .focus(|style| style.border_color(rgb(ACCENT)))
            .hover(|style| style.border_color(rgb(ACCENT)))
            .on_click(cx.listener(|this, _, window, cx| {
                this.recording_paste_shortcut = true;
                this.paste_shortcut_focus_handle.focus(window, cx);
                cx.notify();
            }))
            .capture_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                if !this.recording_paste_shortcut {
                    return;
                }

                window.prevent_default();
                cx.stop_propagation();

                match event.keystroke.key.as_str() {
                    "escape" => {
                        this.recording_paste_shortcut = false;
                        cx.notify();
                    }
                    "backspace" | "delete" => {
                        this.set_paste_shortcut(settings::PasteShortcut::Disabled, cx);
                    }
                    _ => {
                        if let Some(shortcut) =
                            settings::PasteShortcut::from_keystroke(&event.keystroke)
                        {
                            this.set_paste_shortcut(shortcut, cx);
                        }
                    }
                }
            }))
            .child(
                div()
                    .flex_1()
                    .text_sm()
                    .text_color(rgb(if self.recording_paste_shortcut {
                        ACCENT
                    } else if current.paste_shortcut.is_disabled() {
                        MUTED_TEXT
                    } else {
                        TEXT
                    }))
                    .child(paste_shortcut_label),
            )
            .child(
                div()
                    .id("settings-paste-shortcut-clear")
                    .w(px(28.0))
                    .h(px(28.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded_sm()
                    .cursor_pointer()
                    .hover(|style| style.bg(rgb(SURFACE_BRIGHT)).text_color(rgb(TEXT)))
                    .on_click(cx.listener(|this, _, _, cx| {
                        cx.stop_propagation();
                        this.set_paste_shortcut(settings::PasteShortcut::Disabled, cx);
                    }))
                    .child(
                        svg()
                            .path(MD_ICON_CLOSE_ASSET)
                            .w(px(18.0))
                            .h(px(18.0))
                            .text_color(rgb(MUTED_TEXT))
                            .hover(|style| style.text_color(rgb(TEXT))),
                    ),
            );

        let rime_toggle_shortcut_label: SharedString = if self.recording_rime_toggle_shortcut {
            "Press a key combination…".into()
        } else {
            current.rime_toggle_shortcut.label().into()
        };
        let rime_toggle_shortcut_focus_handle = self.rime_toggle_shortcut_focus_handle.clone();
        let rime_toggle_shortcut_input = div()
            .id("settings-rime-toggle-shortcut-input")
            .w_full()
            .h(px(36.0))
            .flex()
            .items_center()
            .px_3()
            .rounded_sm()
            .border_1()
            .border_color(rgb(if self.recording_rime_toggle_shortcut {
                ACCENT
            } else {
                SURFACE_BRIGHT
            }))
            .bg(rgb(SURFACE))
            .track_focus(&rime_toggle_shortcut_focus_handle)
            .focus(|style| style.border_color(rgb(ACCENT)))
            .hover(|style| style.border_color(rgb(ACCENT)))
            .on_click(cx.listener(|this, _, window, cx| {
                this.recording_rime_toggle_shortcut = true;
                this.rime_toggle_shortcut_focus_handle.focus(window, cx);
                cx.notify();
            }))
            .capture_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                if !this.recording_rime_toggle_shortcut {
                    return;
                }

                window.prevent_default();
                cx.stop_propagation();

                match event.keystroke.key.as_str() {
                    "escape" => {
                        this.recording_rime_toggle_shortcut = false;
                        cx.notify();
                    }
                    "backspace" | "delete" => {
                        this.set_rime_toggle_shortcut(settings::RimeToggleShortcut::Disabled, cx);
                    }
                    _ => {
                        if let Some(shortcut) =
                            settings::RimeToggleShortcut::from_keystroke(&event.keystroke)
                        {
                            this.set_rime_toggle_shortcut(shortcut, cx);
                        }
                    }
                }
            }))
            .child(
                div()
                    .flex_1()
                    .text_sm()
                    .text_color(rgb(if self.recording_rime_toggle_shortcut {
                        ACCENT
                    } else if current.rime_toggle_shortcut.is_disabled() {
                        MUTED_TEXT
                    } else {
                        TEXT
                    }))
                    .child(rime_toggle_shortcut_label),
            )
            .child(
                div()
                    .id("settings-rime-toggle-shortcut-clear")
                    .w(px(28.0))
                    .h(px(28.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded_sm()
                    .cursor_pointer()
                    .hover(|style| style.bg(rgb(SURFACE_BRIGHT)).text_color(rgb(TEXT)))
                    .on_click(cx.listener(|this, _, _, cx| {
                        cx.stop_propagation();
                        this.set_rime_toggle_shortcut(settings::RimeToggleShortcut::Disabled, cx);
                    }))
                    .child(
                        svg()
                            .path(MD_ICON_CLOSE_ASSET)
                            .w(px(18.0))
                            .h(px(18.0))
                            .text_color(rgb(MUTED_TEXT))
                            .hover(|style| style.text_color(rgb(TEXT))),
                    ),
            );

        let bundled_rime_runtime = Self::uses_bundled_rime_runtime();
        let rime_library_input = self.rime_path_input(
            RimePathField::Library,
            Self::rime_path_value(&current, RimePathField::Library),
            if bundled_rime_runtime {
                "Bundled librime"
            } else {
                "Auto-detect librime"
            },
            bundled_rime_runtime,
            cx,
        );
        let rime_data_input = self.rime_path_input(
            RimePathField::Data,
            Self::rime_path_value(&current, RimePathField::Data),
            if bundled_rime_runtime {
                "Bundled Rime data"
            } else {
                "Use NVIM_GPUI_RIME_SHARED_DIR"
            },
            bundled_rime_runtime,
            cx,
        );
        let rime_user_data_input = self.rime_path_input(
            RimePathField::UserData,
            Self::rime_path_value(&current, RimePathField::UserData),
            "Application support/rime",
            true,
            cx,
        );
        let rime_source = self.source.clone();
        let rime_library_detect = option_button(
            "settings-rime-library-auto-detect",
            "Detect",
            current.rime_library_auto_detect,
            move |cx| {
                rime_source.update(cx, |view, cx| {
                    let mut next = view.app.settings_value();
                    next.rime_library_dir.clear();
                    next.rime_library_auto_detect = true;
                    view.update_settings(next);
                    cx.notify();
                });
            },
        );
        let mut rime_library_control = div()
            .w_full()
            .min_w_0()
            .flex()
            .flex_1()
            .items_center()
            .gap_2()
            .child(rime_library_input);
        if !bundled_rime_runtime {
            rime_library_control = rime_library_control.child(rime_library_detect);
        }
        let rime_user_data_open = div()
            .id("settings-open-rime-user-data")
            .px_3()
            .py_2()
            .rounded_sm()
            .text_sm()
            .flex_shrink_0()
            .bg(rgb(SURFACE_BRIGHT))
            .text_color(rgb(TEXT))
            .cursor_pointer()
            .hover(|style| style.bg(rgb(0x45475a)))
            .on_click(cx.listener(|this, _, _, cx| {
                this.open_rime_user_data_directory(cx);
            }))
            .child("Open");
        let mut rime_user_data_control = div().w_full().flex().flex_col().gap_1().child(
            div()
                .w_full()
                .flex()
                .items_center()
                .gap_2()
                .child(rime_user_data_input)
                .child(rime_user_data_open),
        );
        if let Some(error) = self.rime_user_data_error.as_ref() {
            rime_user_data_control = rime_user_data_control.child(
                div()
                    .text_sm()
                    .text_color(rgb(0xf38ba8))
                    .child(format!("Could not open Rime data: {error}")),
            );
        }
        let rime_test_block_reason = Self::rime_test_block_reason(&current);
        let rime_test_ready = rime_test_block_reason.is_none();
        let rime_test_running = matches!(self.rime_test_status, Some(RimeTestStatus::Testing));
        let rime_test_enabled = rime_test_ready && !rime_test_running;
        let rime_test_button = div()
            .id("settings-rime-test")
            .mx(px(2.0))
            .px_3()
            .py_2()
            .rounded_sm()
            .text_sm()
            .flex_shrink_0()
            .bg(rgb(if rime_test_enabled {
                SURFACE_BRIGHT
            } else {
                SURFACE
            }))
            .text_color(rgb(if rime_test_enabled { TEXT } else { MUTED_TEXT }))
            .when(rime_test_enabled, |element| {
                element
                    .cursor_pointer()
                    .hover(|style| style.bg(rgb(0x45475a)))
            })
            .on_click(cx.listener(|this, _, _, cx| {
                this.test_rime_configuration(cx);
            }))
            .child(if rime_test_running {
                "Testing…"
            } else {
                "Test"
            });
        let rime_test_status = self.rime_test_status.as_ref().map(|status| match status {
            RimeTestStatus::Testing => (MUTED_TEXT, "Testing librime…".to_owned()),
            RimeTestStatus::Complete(Ok(())) => (
                ACCENT,
                "Success: Rime configuration loaded; session created.".to_owned(),
            ),
            RimeTestStatus::Complete(Err(error)) => (
                0xf38ea8,
                format!("Failed: Rime configuration failed: {error}"),
            ),
            RimeTestStatus::Blocked(reason) => (MUTED_TEXT, format!("Not ready: {reason}")),
        });
        let rime_test_requirement = rime_test_block_reason
            .as_ref()
            .map(|reason| (MUTED_TEXT, format!("Not ready: {reason}")));

        let mut ime_content = div().w_full().child(row(
            "Input method",
            "Choose the text input backend used while editing.",
            ime_backend_combo,
        ));
        if current.ime_backend == settings::ImeBackend::Rime {
            let mut rime_content = div()
                .w_full()
                .child(row(
                    "Candidate layout",
                    "Show Rime candidates in a vertical list or a horizontal row.",
                    rime_layout_combo,
                ))
                .child(row(
                    "Activation shortcut",
                    "Toggle the built-in Rime backend. Changes to this shortcut are saved immediately.",
                    rime_toggle_shortcut_input,
                ));
            if let Some((color, status)) = rime_test_requirement {
                rime_content = rime_content.child(
                    div()
                        .mx_3()
                        .mb_2()
                        .text_sm()
                        .text_color(rgb(color))
                        .child(status),
                );
            }
            rime_content = rime_content
                .child(row(
                    "librime directory",
                    if bundled_rime_runtime {
                        "Read-only path to the librime library shipped in the application bundle."
                    } else {
                        "Library path or directory. Automatic detection checks NVIM_GPUI_RIME_LIBRARY, then bundled and system paths."
                    },
                    rime_library_control,
                ))
                .child(row(
                    "Rime data directory",
                    if bundled_rime_runtime {
                        "Read-only schema and dictionary data shipped in the application bundle."
                    } else {
                        "Shared schema and dictionary data. Leave empty to use NVIM_GPUI_RIME_SHARED_DIR."
                    },
                    rime_data_input,
                ))
                .child(row(
                    "User data directory",
                    "Writable Rime user data in the nvim-gpui application-support directory.",
                    rime_user_data_control,
                ))
                .child(
                    div()
                        .mx_3()
                        .mb_3()
                        .text_sm()
                        .font_weight(FontWeight(600.0))
                        .text_color(rgb(WARNING))
                        .child("Warning: Changes to librime and Rime data directories take effect after restarting nvim-gpui."),
                )
                .child(row(
                    "Test Rime configuration",
                    "Load the configured librime and create a session.",
                    rime_test_button,
                ));
            if let Some((color, status)) = rime_test_status {
                rime_content = rime_content.child(
                    div()
                        .mx_3()
                        .mb_3()
                        .mt_1()
                        .text_sm()
                        .text_color(rgb(color))
                        .child(status),
                );
            }
            ime_content = ime_content.child(rime_content);
        }

        let startup_options = div()
            .w_full()
            .flex()
            .flex_col()
            .child(combo_option(
                "settings-startup-on",
                "On",
                current.startup_maximized,
                cx.listener(|this, _, _, cx| {
                    this.apply_setting(|settings| settings.startup_maximized = true, cx);
                }),
            ))
            .child(combo_option(
                "settings-startup-off",
                "Off",
                !current.startup_maximized,
                cx.listener(|this, _, _, cx| {
                    this.apply_setting(|settings| settings.startup_maximized = false, cx);
                }),
            ));
        let startup_options = combo_box(
            "settings-startup-combo",
            if current.startup_maximized {
                "On"
            } else {
                "Off"
            },
            self.open_combo == Some(SettingsCombo::StartupMaximized),
            startup_options,
            cx.listener(|this, _, _, cx| this.toggle_combo(SettingsCombo::StartupMaximized, cx)),
        );

        let titlebar_options = div()
            .w_full()
            .flex()
            .flex_col()
            .child(combo_option(
                "settings-titlebar-on",
                "On",
                current.show_titlebar,
                cx.listener(|this, _, _, cx| {
                    this.apply_setting(|settings| settings.show_titlebar = true, cx);
                }),
            ))
            .child(combo_option(
                "settings-titlebar-off",
                "Off",
                !current.show_titlebar,
                cx.listener(|this, _, _, cx| {
                    this.apply_setting(|settings| settings.show_titlebar = false, cx);
                }),
            ));
        let titlebar_options = combo_box(
            "settings-titlebar-combo",
            if current.show_titlebar { "On" } else { "Off" },
            self.open_combo == Some(SettingsCombo::ShowTitlebar),
            titlebar_options,
            cx.listener(|this, _, _, cx| this.toggle_combo(SettingsCombo::ShowTitlebar, cx)),
        );

        let mut update_check_options = div().w_full().flex().flex_col();
        update_check_options = update_check_options.child(combo_option(
            "settings-update-checks-on",
            "On",
            current.check_for_updates,
            cx.listener(|this, _, _, cx| {
                this.apply_setting(|settings| settings.check_for_updates = true, cx);
            }),
        ));
        update_check_options = update_check_options.child(combo_option(
            "settings-update-checks-off",
            "Off",
            !current.check_for_updates,
            cx.listener(|this, _, _, cx| {
                this.apply_setting(|settings| settings.check_for_updates = false, cx);
            }),
        ));
        let update_check_options = combo_box(
            "settings-update-checks-combo",
            if current.check_for_updates {
                "On"
            } else {
                "Off"
            },
            self.open_combo == Some(SettingsCombo::UpdateChecks),
            update_check_options,
            cx.listener(|this, _, _, cx| this.toggle_combo(SettingsCombo::UpdateChecks, cx)),
        );

        let update_status = self.source.read(cx).app.update_status.clone();
        let update_status_label = match &update_status {
            update_check::Status::NeverChecked => "Not checked yet.".to_owned(),
            update_check::Status::Checking => "Checking for updates…".to_owned(),
            update_check::Status::UpToDate => "You are using the latest version.".to_owned(),
            update_check::Status::Available { version, .. } => {
                format!("Version {version} is available.")
            }
            update_check::Status::Failed(error) => format!("Could not check for updates: {error}"),
        };
        let update_status_color = match &update_status {
            update_check::Status::Failed(_) => WARNING,
            update_check::Status::Available { .. } => ACCENT,
            _ => MUTED_TEXT,
        };
        let update_is_checking = matches!(&update_status, update_check::Status::Checking);
        let update_source = self.source.clone();
        let check_updates_button = option_button(
            "settings-check-for-updates",
            if update_is_checking {
                "Checking…"
            } else {
                "Check now"
            },
            update_is_checking,
            move |cx| {
                update_source.update(cx, |view, cx| view.start_update_check(cx));
            },
        );
        let mut update_actions = div()
            .w_full()
            .flex()
            .items_center()
            .gap_2()
            .child(check_updates_button);
        if let update_check::Status::Available { url, .. } = update_status {
            update_actions = update_actions.child(
                div()
                    .id("settings-open-update")
                    .px_3()
                    .py_2()
                    .rounded_sm()
                    .text_sm()
                    .bg(rgb(SURFACE_BRIGHT))
                    .text_color(rgb(TEXT))
                    .cursor_pointer()
                    .hover(|style| style.bg(rgb(0x45475a)))
                    .on_click(move |_, _, cx| cx.open_url(&url))
                    .child("Open release"),
            );
        }
        let update_status_control = div()
            .w_full()
            .flex()
            .flex_col()
            .gap_1()
            .child(
                div()
                    .text_sm()
                    .text_color(rgb(update_status_color))
                    .child(update_status_label),
            )
            .child(update_actions);

        #[cfg(target_os = "macos")]
        let quit_on_window_close = checkbox(
            "settings-quit-on-window-close",
            "Quit when the main window closes",
            current.quit_on_window_close,
            cx.listener(|this, _, _, cx| {
                this.apply_setting(
                    |settings| {
                        settings.quit_on_window_close = !settings.quit_on_window_close;
                    },
                    cx,
                );
            }),
        );

        #[cfg(target_os = "macos")]
        let allow_multiple_instances = checkbox(
            "settings-allow-multiple-instances",
            "Allow multiple instances",
            current.allow_multiple_instances,
            cx.listener(|this, _, _, cx| {
                this.apply_setting(
                    |settings| {
                        settings.allow_multiple_instances = !settings.allow_multiple_instances;
                    },
                    cx,
                );
            }),
        );

        let mut log_options = div().w_full().flex().flex_col();
        for (index, level) in [
            settings::LogLevel::Off,
            settings::LogLevel::Error,
            settings::LogLevel::Warn,
            settings::LogLevel::Info,
            settings::LogLevel::Debug,
            settings::LogLevel::Trace,
        ]
        .into_iter()
        .enumerate()
        {
            log_options = log_options.child(combo_option(
                ("settings-log-level", index),
                level.label(),
                current.log_level == level,
                cx.listener(move |this, _, _, cx| {
                    this.apply_setting(|settings| settings.log_level = level, cx);
                }),
            ));
        }
        let log_options = combo_box(
            "settings-log-level-combo",
            current.log_level.label(),
            self.open_combo == Some(SettingsCombo::LogLevel),
            log_options,
            cx.listener(|this, _, _, cx| this.toggle_combo(SettingsCombo::LogLevel, cx)),
        );
        let log_directory_label = crate::logging::log_directory()
            .map(|path| path.display().to_string())
            .unwrap_or_else(|| "Log directory unavailable".to_owned());
        let mut log_directory_control = div().w_full().flex().flex_col().gap_1().child(
            div()
                .w_full()
                .flex()
                .items_center()
                .gap_2()
                .child(
                    div()
                        .flex_1()
                        .h(px(36.0))
                        .flex()
                        .items_center()
                        .px_3()
                        .rounded_sm()
                        .border_1()
                        .border_color(rgb(SURFACE_BRIGHT))
                        .bg(rgb(SURFACE))
                        .text_sm()
                        .text_color(rgb(TEXT))
                        .child(
                            div()
                                .w_full()
                                .overflow_hidden()
                                .whitespace_nowrap()
                                .text_ellipsis()
                                .child(log_directory_label),
                        ),
                )
                .child(
                    div()
                        .id("settings-open-log-directory")
                        .px_3()
                        .py_2()
                        .rounded_sm()
                        .text_sm()
                        .bg(rgb(SURFACE_BRIGHT))
                        .text_color(rgb(TEXT))
                        .cursor_pointer()
                        .hover(|style| style.bg(rgb(0x45475a)))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.open_log_directory(cx);
                        }))
                        .child("Open"),
                ),
        );
        if let Some(error) = self.log_directory_error.as_ref() {
            log_directory_control = log_directory_control.child(
                div()
                    .text_sm()
                    .text_color(rgb(0xf38ba8))
                    .child(format!("Could not open logs: {error}")),
            );
        }

        let source = self.source.clone();
        let cli_options = div().w_full().flex().items_center().child(option_button(
            "settings-cli-install",
            if cli_available {
                "Installed"
            } else {
                "Install CLI (gpvim)"
            },
            cli_available,
            move |cx| {
                let source = source.clone();
                let task = cx.background_spawn(async move { helper::install() });
                cx.spawn(async move |cx| {
                    let result = task.await;
                    source.update(cx, |view, cx| {
                        view.app.set_cli_install_error(result.err());
                        cx.notify();
                    });
                })
                .detach();
            },
        ));

        let application_behavior = div().w_full().child(row(
            "Startup maximized",
            "Open the main editor window in its maximized state.",
            startup_options,
        ));
        let application_behavior = application_behavior
            .child(row(
                "Title bar",
                "Show the nvim-gpui title bar with the Settings and About buttons. Turning it off uses the system title bar. Takes effect after restart.",
                titlebar_options,
            ))
                .child(row(
                "Automatic update checks",
                "Check for new stable nvim-gpui releases once per day in the background.",
                update_check_options,
            ))
            .child(row(
                "Updates",
                "Check for updates manually and open the release page when a newer version is available.",
                update_status_control,
            ));
        #[cfg(target_os = "macos")]
        let application_behavior = application_behavior
            .child(row(
                "Quit behavior",
                "Choose whether closing the main editor window also exits nvim-gpui.",
                quit_on_window_close,
            ))
            .child(row(
                "Instance behavior",
                "Allow another nvim-gpui process to run at the same time.",
                allow_multiple_instances,
            ));
        let application_behavior = application_behavior
            .child(row(
                "Log level",
                "Write runtime logs at the selected level. Logging is disabled by default.",
                log_options,
            ))
            .child(row(
                "Log directory",
                "Read-only location used for runtime log files.",
                log_directory_control,
            ));

        let mut content = div()
            .id("settings-scroll")
            .flex_1()
            .overflow_y_scroll()
            .px_6()
            .py_5()
            .bg(rgb(BACKGROUND))
            .text_color(rgb(TEXT))
            .child(section(
                "Application behavior",
                application_behavior,
            ))
            .child(section(
                "Font and image",
                div()
                    .w_full()
            .child(row(
                        "Font size",
                        "Shared size for guifont, guifontwide, and Nerd Font glyphs.",
                        font_size_options,
                    ))
            .child(row(
                        "guifont",
                        "Ordered monospace fallback chain. Neovim's guifont chain is appended when configured.",
                        guifont_editor,
                    ))
                    .child(row(
                        "guifontwide",
                        "Ordered chain for wide characters. Leave it empty to use the system/default chain.",
                        guifontwide_editor,
                    ))
                    .child(row(
                        "Nerd font",
                        "Font used for bundled Nerd Font fallback glyphs.",
                        nerd_font_options,
                    ))
                    .child(row(
                        "Fallback mode",
                        "Choose whether missing Nerd glyphs use the selected fallback font.",
                        fallback_options,
                    ))
                    .child(row(
                        "Image cache size",
                        "Maximum unplaced Kitty Graphics Protocol image data kept in memory.",
                        cache_options,
                    )),
            ))
            .child(section(
                "Animation",
                div()
                    .flex()
                    .flex_col()
                    .child(row(
                        "Cursor animation",
                        "Animate cursor movement between cells. This may reduce responsiveness or increase CPU usage.",
                        cursor_animation_options,
                    ))
                    .child(row(
                        "Scrolling animation",
                        "Animate viewport scrolling. This may reduce responsiveness or increase CPU usage during continuous movement.",
                        scrolling_animation_options,
                    )),
            ))
            .child(section(
                "IME",
                ime_content,
            ))
            .child(section(
                "Clipboard",
                row(
                    "Paste shortcut",
                    "Read the local system clipboard and paste it through Neovim.",
                    paste_shortcut_input,
                ),
            ))
            .child(section(
                "Utils",
                row(
                    "Command-line helper",
                    "Install gpvim and gpvimdiff so files can be opened or compared from a terminal.",
                    cli_options,
                ),
            ));

        if let Some(error) = save_error {
            content = content.child(
                div()
                    .mt_4()
                    .text_sm()
                    .text_color(rgb(0xf38ba8))
                    .child(format!("Settings could not be saved: {error}")),
            );
        }

        if let Some(error) = cli_install_error {
            content = content.child(
                div()
                    .mt_4()
                    .text_sm()
                    .text_color(rgb(0xf38ba8))
                    .child(format!("gpvim could not be installed: {error}")),
            );
        }

        let mut root = div().size_full().flex().flex_col().bg(rgb(BACKGROUND));
        root = root.on_any_mouse_down(cx.listener(|this, _, _, cx| {
            let font_list_closed = this.close_font_chain_list();
            let combo_closed = this.open_combo.take().is_some();
            if font_list_closed || combo_closed {
                cx.notify();
            }
        }));
        root = root.on_mouse_down_out(cx.listener(|this, _, _, cx| {
            this.commit_rime_path_edit(cx);
            let font_chain_closed = this.font_chain_editing.take().is_some();
            let combo_closed = this.open_combo.take().is_some();
            if font_chain_closed || combo_closed {
                cx.notify();
            }
        }));
        if themed_titlebar_enabled() {
            root = root.child(themed_titlebar(
                "nvim-gpui settings".to_owned(),
                BACKGROUND,
                TEXT,
                None,
                None,
                window.is_maximized(),
            ));
        }
        root.child(content)
    }
}
