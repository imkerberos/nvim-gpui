# Changelog

All notable changes to nvim-gpui are documented here.

## [0.9.0-dev] - Unreleased

### Changed

- Migrated to standalone GPUI 0.3.0 and asynchronous window creation.
  Building from source now requires Rust 1.100 or newer.
- Use the Linux text backend's font cascade for mixed glyphs within a cell.
  Adjacent cells with matching styles share a text run.
- Check for stable GitHub releases with downloadable assets in a background
  worker without relying on Zed's HTTP client.

### Fixed

- Coalesce repeated Settings and About requests while a window is opening.
- Recognize GPUI's Linux headless mode and report wgpu adapter failures.

## [0.8.2] - 2026-11-19

### Fixed

- Escape literal `<` characters sent to Neovim so text input and normal/visual
  mode dedent commands work correctly (issue #9).

## [0.8.1] - 2026-10-17

### Added

- The themed title bar can be disabled in Settings to use the system title bar.
  `:GpvimSettings` opens Settings when the themed title bar is hidden.
- Set the GUI window size through Neovim's `columns` and `lines` options,
  including startup settings and remote `UIEnter` autocommands.

### Improved

- Horizontal wheel and Shift+wheel scrolling now move in the expected direction.

### Fixed

- Redraw batches stop at the first `flush`, keeping subsequent redraws separate.

### Thanks

- Thanks to Om Kashyap Avashia ([@omavashia2005](https://github.com/omavashia2005))
  for the optional themed title bar and `:GpvimSettings`
  (PR [#3](https://github.com/imkerberos/nvim-gpui/pull/3)).
- Thanks to Kazuki Sakamoto ([@splhack](https://github.com/splhack)) for window
  sizing, horizontal scrolling, and redraw batching (PRs
  [#4](https://github.com/imkerberos/nvim-gpui/pull/4),
  [#5](https://github.com/imkerberos/nvim-gpui/pull/5),
  [#6](https://github.com/imkerberos/nvim-gpui/pull/6)).

## [0.8.0] - 2026-10-05
### Added

- Settings supports editable font fallback chains with live fuzzy search and
  keyboard selection of font families.

### Improved

- Grid cells are rendered directly and background painting is batched, reducing
  per-row view overhead.
- Inline images follow the text grid's scrolling animation and remain aligned
  with the text while scrolling.

### Fixed

- Files opened from Finder now wait for embedded Neovim startup to complete so
  filetype detection and startup plugins can process them correctly.

## [0.7.6] - 2026-10-03

### Added

- Ordered font fallback chains for `guifont` and `guifontwide`, editable as
  font tokens in Settings and supported in Neovim's font option parsing.
- Separate Cursor and Scrolling animation switches in Settings, both enabled
  by default.
- Reusable, manually triggered preview builds for testing changes before a
  release.

### Improved

- Grid rendering retains unchanged rows, limits work to visible regions, and
  reduces repeated font selection and text shaping during redraws and scrolling.
- Settings controls use Material Design icons, and the repository's test
  Neovim configuration installs its plugins through lazy.nvim without Nix.

### Fixed

- Preserve bold and italic styling across font fallback and grid text shaping,
  including Markdown text rendered with conceal.
- Repaint changed grid rows at Neovim redraw boundaries so floating previews
  and other rapidly updated content do not retain the previous state.
- Avoid horizontal seams where cached grid rows clip or cover glyphs that
  extend across line boundaries.

## [0.7.5] - 2026-09-15

### Added

- Switchable Rime double-pinyin schemas, including Xiaohe (Flypy) and other
  built-in double-pinyin schemes.
- Curated Rime starter data now includes the selected double-pinyin schemas and
  can download pinned official data archives by default.

### Improved

- Kitty graphics parsing now handles explicit transmit-and-display commands and
  pixel-sized image placements for improved compatibility with image clients.
- Non-macOS application icons use the available canvas more effectively, while
  the macOS icon remains unchanged and the titlebar keeps a padded variant.

### Fixed

- Long Rime candidate text is measured using the actual GUI fonts and no longer
  gets clipped at the edge of the candidate popup.
- macOS document associations now use file-extension declarations correctly,
  allowing supported files to be opened with nvim-gpui from Finder.

## [0.7.4] - 2026-09-14

### Added

- Settings now exposes a shared font-size control and enumerated `guifont` and
  `guifontwide` choices, with platform-aware defaults and Neovim font
  fallbacks.
- Startup grid sizing is derived from the selected fonts for local and remote
  Neovim sessions, including maximized startup.
- Bundled Symbols Nerd Font families are available without a system Nerd Font
  installation.

### Improved

- Neovim startup and session state are initialized after the final window/grid
  size is known, preserving useful startup diagnostics and reducing initial
  flicker.
- Terminal device-status requests now receive the expected DSR response so
  Neovim startup does not wait for a timeout.

### Fixed

- Bundled Nerd Font icons now render in Settings and Rime page indicators on
  macOS, Linux, and Windows.
- Font enumeration accepts Unicode-capable fonts based on actual glyph
  coverage instead of family-name heuristics.

## [0.7.3] - 2026-09-12

### Improved

- Improved redraw performance.
- Improved Rime's thread safety.

## [0.7.2] - 2026-09-11

### Fixed

- Command-line and terminal input contexts now default to English and keep
  their Rime state independent from Insert mode while still allowing an
  explicit switch to Chinese.
- Rime's first deployment no longer blocks application startup; deployment
  runs asynchronously in the background.

## [0.7.1] - 2026-09-10

### Added

- Background and manual stable-release update checks in Settings.
- Fedora RPM packaging for x86_64 and aarch64, plus an Arch Linux x86_64
  package build.
- Direct latest-release download assets for Debian/Ubuntu, Fedora, Arch Linux,
  macOS, and Windows.

### Fixed

- Debian package metadata now declares the required GUI, font, graphics, and
  input-method runtime dependencies.

## [0.7.0] - 2026-09-09

### Added

- Neovim 0.13.x multicursor overlay support through `win_extmark`, including
  namespace discovery and stale cursor cleanup.
- A `--health-check` command that reports operating-system, display, graphics,
  and GPUI renderer information.
- Windows custom titlebar icons for minimize, maximize, restore, and close.

### Improved

- Startup diagnostics now provide clearer graphics-backend and display errors,
  including Vulkan, OpenGL, and platform GPU probes.
- Invalid nvim-gpui options are rejected before Neovim starts. Neovim options
  can be passed explicitly after `--`.

### Fixed

- Windows custom decoration maximize/restore behavior and titlebar button
  hover states.
- Neovim startup failures no longer leave an unusable empty GPUI window open.

## [0.6.2] - 2026-09-08

### Fixed

- Inline IME preedit text now shifts buffer and virtual text to the right
  instead of covering it.

## [0.6.1] - 2026-09-08

### Added

- Files opened from Finder on macOS, common Linux file managers, or Explorer
  on Windows now open in the embedded Neovim session.
- Files and directories can be dragged into the nvim-gpui window in embedded
  mode; remote sessions explain that opening local paths is unsupported.
- The Windows installer can add `nvim-gpui` and `gpvim` to the current user's
  PATH.

- Fixed various bugs.

## [0.6.0] - 2026-09-07

### Added

- Version-aware Neovim UI protocol handling for Neovim 0.10, 0.11, and 0.12+.
- Connection startup handling with configurable remote TCP timeouts and clear
  startup errors.
- Ubuntu x86_64 and aarch64 package builds with desktop integration and
  architecture-specific application icons.
- Windows x86_64 development bootstrap, directory bundles, bundled Rime
  runtime, and Inno Setup installers, including Windows 11 on Arm support.
- Ubuntu test-environment setup with IBus/libpinyin, system librime, Rime
  data, and a compatible Neovim test executable.

### Improved

- Reduced rendering work by clipping grid prepaint operations to visible
  content.
- Improved multigrid rendering, floating-window ordering, legacy redraw
  payload handling, and startup/reconnection behavior.

### Fixed

- Fixed several platform-specific titlebar, close-button, Rime setup, and
  package-generation issues.

## [0.5.0] - 2026-09-05

### Added

- Built-in native Rime input support with preedit text, candidate popup,
  candidate navigation, modifier-key handling, and commit routing across
  Insert, command-line, prompt, and terminal contexts.
- Rime status indicator and context menu in the custom titlebar, including
  redeploy and opening the application-private user data directory.
- Rime settings for backend selection, candidate layout, activation shortcut,
  runtime detection, configuration testing, and platform-specific runtime
  paths.
- GPUI-owned unsaved-changes confirmation when the main window is closed.

### Improved

- Rime user data is isolated under nvim-gpui's application-support directory;
  the application does not use `~/Library/Rime` or expose librime's internal
  build directories as settings.
- macOS bundles now carry a private librime runtime and curated read-only
  starter data, while Linux keeps system librime paths available.
- Fixed various bugs.

### Packaging

- Added reproducible librime runtime staging and macOS AppBundle/DMG flows,
  with a Windows runtime and directory-bundle builder available for local
  validation.
- Windows packaging remains excluded from CI/CD until it can be validated on a
  Windows host.

## [0.4.0] - 2026-09-04

### Improved

- Refactored multigrid rendering around an explicit compositor frame with
  shared layer geometry, clipping, paint order, and semantic layer context.
- Routed mouse hit testing through compositor layers, including topmost float
  selection and drag/release capture for the original grid.
- Centralized highlight resolution for default colors, floating surfaces,
  reverse, blend, dim, cursor, decorations, and inline composition text.
- Separated Neovim's logical cell spans from glyph metrics; wide cells now
  follow protocol continuation markers and Nerd Font symbols no longer consume
  adjacent padding cells.
- Calculated IME cursor offsets from Unicode grapheme and display-width rules,
  including the `ambiwidth` and `emoji` UI options.

## [0.3.0] - 2026-09-04

### Added

- Inline system IME composition with marked text and caret tracking across
  multigrid layouts.
- Local system clipboard integration through Neovim's `nvim_paste` API.
- Remote clipboard bridging for Neovim sessions connected over RPC.
- Configurable paste shortcut, including Cmd-V, Ctrl-V, and disabled states.
- Bounded asynchronous file logging with `flexi_logger`.
- Settings UI for fonts, fallback behavior, startup state, image cache size,
  paste shortcut, and the command-line helper.

### Improved

- Redraw state is applied atomically at `flush`, with stronger protocol and
  session lifecycle coverage.
- IME coordinates follow the active cursor grid instead of assuming the main
  grid.
- GUI, widget, Neovim window, grid, and application state modules are more
  clearly separated.
- Development documentation now describes the IME, clipboard, and logging
  behavior and the current macOS-only platform scope.

## [0.2.0] - 2026-09-03

### Added

- RPC request/reply support for communication with Neovim.
- Automatic reconnection after an unexpected Neovim exit or lost connection.
- Mouse input support.
- Viewport rendering for scrolling and partially visible windows.
- Global jelly cursor animation, including movement between split windows.

### Improved

- Floating-window rendering with better layering, transparency, and clipping.
- Image previews in floating windows.
- Startup sizing and redraw behavior to reduce visible flicker.
- Theme synchronization for the editor surface and custom titlebar.
- Internal application, grid, and Neovim module organization.
- Input processing no longer relies on continuous polling.

## [0.1.0] - 2026-09-02

Initial public release.
