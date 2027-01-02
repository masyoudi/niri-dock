# niri-dock

![niri-dock screenshot](docs/screenshots/niri-dock.png)

A dock and application picker for the Niri Wayland compositor, built with Rust and Iced. The dock shows pinned applications and running windows, can filter windows by workspace, and includes auto-hide, context menus, an in-app settings panel, live config reload, live application catalog refresh, and single-instance CLI control.

This project is under active development. Placement and interaction behavior may change. The dock can be placed on the top, bottom, left, or right edge.

## Contents

- [Requirements](#requirements)
- [Run the application](#run-the-application)
- [Using the dock](#using-the-dock)
- [Configuration](#configuration)
- [Development](#development)
- [Project layout](#project-layout)
- [Troubleshooting](#troubleshooting)
- [Vendored Iced renderer](#vendored-iced-renderer)
- [License](#license)

## Requirements

- Linux in a Wayland session running Niri
- Rust and Cargo 1.92 or newer
- `pkg-config` and development headers for GLib/GIO
- A working graphics stack supported by `wgpu` (including the Vulkan runtime used by the enabled backend)

Native package names differ between distributions. Install the development packages for GLib/GIO and the graphics backend before building if Cargo reports a missing system library or `pkg-config` file.

The application reads Niri's IPC socket from `NIRI_SOCKET`, which Niri normally provides to processes started in its session. Launch the dock from that session so the socket and Wayland display are available.

## Run the application

Build and launch in release mode:

```sh
cargo run --release
```

For a development build with faster incremental rebuilds:

```sh
cargo run
```

To build and install the release binary into `~/.local/bin`:

```sh
make install
```

Use `make install BINDIR=/some/other/bin` to install somewhere else. `make check` and `make test` run the format, lint, compile, and test checks.

You can then launch `niri-dock` from a terminal inside Niri or add it to your Niri startup commands using the path where you installed it. This repository does not currently provide a package or system service.

Only one dock instance runs per session. A second launch without arguments exits when an instance is already running. Control the running dock from the command line:

```sh
niri-dock --toggle
niri-dock --show
niri-dock --hide
```

`--show` keeps the dock visible until `--hide` or `--toggle`; `--hide` hides it even when configured as always visible. If no instance is running, `--show` and `--toggle` start the dock visible. Commands use the Unix socket at `${XDG_RUNTIME_DIR:-/tmp}/niri-dock.sock`.

The application prints the config path on startup. If the config is missing or invalid, it starts with built-in defaults and reports a status in Settings. Saving settings writes a valid config to the user config path.

## Using the dock

- Move the pointer to the configured dock edge to reveal the dock when auto-hide is enabled. The trigger thickness and show/hide delays are configurable.
- Select the applications button to open the application picker. Search by application name, launch an app, or pin/unpin it from the picker row. The application catalog refreshes automatically when desktop entries are installed, updated, or removed. Desktop entries with `Hidden=true` or `NoDisplay=true` are excluded.
- Select a pinned app to launch or focus it. Right-click a pinned app for **New window** and **Unpin** actions. Repeated launches within 6 seconds are ignored while the app is launching, and the icon shows launch feedback.
- Select a running window to focus it. Middle-click it to close the window. Right-click it to open its context menu; available actions include **New window** when the app can be identified and **Close window**. Middle-clicking a pinned app with a running window closes that window.
- Drag pinned items to change their order. The dock can scroll when its contents exceed the configured maximum width.
- Open **Settings** from the picker to edit appearance, visibility, animation, workspace filtering, and monitor selection. Changes are staged until **Apply and save** is selected. **Reset defaults** resets the settings draft.
- When the picker is open, Up/Down moves the selected application, Enter launches it, and Escape closes the picker. In Settings, Tab and Shift+Tab move focus; arrow keys adjust focused choices and sliders.

## Configuration

The user config is stored at:

```text
${XDG_CONFIG_HOME:-$HOME/.config}/niri-dock/config.toml
```

[`config/default.toml`](config/default.toml) is the checked-in example and starting reference. The application does not overwrite an existing user config on launch. Settings saved in the UI update the user config file.

The dock watches the user config file and reloads changes live. An invalid edit keeps the current settings and reports the error in Settings; a valid edit applies immediately. If Settings is open, a valid external edit waits until Settings closes and does not overwrite an unsaved draft.

Example:

```toml
[dock]
position = "bottom"
scrollbar = "automatic"
indicator_style = "pill"
background_mode = "linear-gradient"
background_color = "#0b0f16"
background_end_color = "#172b45"
background_angle_deg = 135
max_width = 1100
icon_size = 38
spacing = 5
padding = 5
inset_px = 8
corner_radius = 16
opacity_percent = 92
border_width = 1
border_style = "solid"
border_color = "#78d6ff4d"
hover_scale_percent = 115
hover_animation_ms = 140

[behavior]
visibility = "auto-hide"
animation_style = "slide"
show_delay_ms = 120
hide_delay_ms = 600
animation_duration_ms = 220
trigger_thickness_px = 12
workspace_mode = "active-workspace"
# monitor = "DP-1"

[[pinned]]
desktop_file = "org.mozilla.firefox.desktop"
match_app_ids = ["firefox"]
```

### Dock options

| Key | Values and effect |
| --- | --- |
| `position` | `"bottom"`, `"top"`, `"left"`, or `"right"`. |
| `scrollbar` | `"hidden"` or `"automatic"`. |
| `indicator_style` | `"dot"`, `"pill"`, or `"bordered"` for running/focused app indicators. |
| `background_mode` | `"solid"` or `"linear-gradient"`. |
| `background_color` | Start/solid color as `#RRGGBB` or `#RRGGBBAA`. |
| `background_end_color` | Gradient end color in the same hex format. |
| `background_angle_deg` | Gradient angle from 0 through 359 degrees. |
| `max_width` | Maximum dock width, 320–8192 pixels. |
| `icon_size` | Icon size, 16–256 pixels. |
| `spacing`, `padding` | Space between items and inner item padding; each can be 0–128 pixels. |
| `inset_px` | Distance of the dock from the screen edge, 0–48 pixels. |
| `corner_radius` | Dock corner radius, 0–128 pixels. |
| `opacity_percent` | Dock opacity from 0 through 100. |
| `border_width` | Border width from 0 through 16 pixels. |
| `border_style` | `"solid"`, `"dashed"`, `"dotted"`, or `"double"`. |
| `border_color` | Border color as `#RRGGBB` or `#RRGGBBAA`. |
| `hover_scale_percent` | Hover scale from 100 through 150 percent. |
| `hover_animation_ms` | Hover animation duration, up to 1000 ms. |

### Behavior options

| Key | Values and effect |
| --- | --- |
| `visibility` | `"auto-hide"` or `"always-visible"`. |
| `animation_style` | `"fade"` or `"slide"`. |
| `show_delay_ms` | Auto-hide reveal delay, up to 10,000 ms. |
| `hide_delay_ms` | Hide delay after leaving the dock, up to 60,000 ms. |
| `animation_duration_ms` | Show/hide animation duration, up to 10,000 ms. |
| `trigger_thickness_px` | Trigger region along the configured dock edge, 1–64 pixels. |
| `workspace_mode` | `"active-workspace"` to show windows from the active workspace, or `"all-workspaces"`. |
| `renderer_backend` | `"vulkan"` (default, avoids loading OpenGL/EGL), `"gl"` (OpenGL/EGL fallback), or `"auto"` (Vulkan and OpenGL/EGL). Overridden by `WGPU_BACKEND`. Changing this setting requires restarting the dock. |
| `monitor` | Optional output connector name, such as `"DP-1"`. Leave unset for automatic selection. Changing this setting requires restarting the dock. |

### Pinned applications

Each `[[pinned]]` entry uses a desktop entry ID ending in `.desktop`. `match_app_ids` is optional and lists extra Niri app IDs that should be treated as the same application. The dock also matches windows by desktop entry ID, startup WM class, `X-Flatpak` ID, executable name, and normalized application name, so explicit matches are usually unnecessary. Usually the picker manages pins and their order; edit this section manually only when you need to set an explicit app ID match.

Configuration keys are strict: unknown keys and invalid values are rejected.

## Development

Check formatting, compile the project, and run the unit tests with:

```sh
cargo fmt -- --check
cargo check
cargo test
```

Run with IPC event logging enabled when investigating compositor updates:

```sh
NIRI_DOCK_DEBUG_IPC=1 cargo run
```

The debug setting is checked once at startup. Unset it for normal use.

### Where to make changes

- Config fields and validation: `src/config/schema.rs` and `src/config/validation.rs`
- Default config example: `config/default.toml`
- Config load/save and backup behavior: `src/config/loader.rs`
- Application state and message handling: `src/app/` (`mod.rs`, `dock.rs`, `popup.rs`, `visibility.rs`, `state.rs`, `pointer.rs`, `subscriptions.rs`)
- Startup entrypoint and CLI flags: `src/main.rs`, `src/ipc.rs`
- Desktop entry discovery and icon caches: `src/desktop.rs`
- Layer-shell geometry, hit-testing, and input regions: `src/layout.rs`
- Niri IPC connection and requests: `src/niri/client.rs`
- Niri event parsing and state updates: `src/niri/events.rs`, `src/niri/parser.rs`, and `src/niri/state.rs`
- UI pieces: `src/ui/` (`dock.rs`, `picker.rs`, `popups.rs`, `settings.rs`, `color_picker.rs`, `pick_list.rs`, `theme.rs`, `widgets.rs`)
- Shared window/workspace models: `src/domain/`

When adding a config option, update the schema/defaults, validation, and `config/default.toml`. If it should be editable in the UI, also update the settings controls and their message/update handling. When changing Niri event support, follow the flow from wire parsing in `src/niri/parser.rs` through `src/niri/state.rs` to message handling in `src/app/dock.rs`.

## Project layout

```text
src/
  app/         application state, message dispatcher, dock/popup/visibility handlers, pointer filter, subscriptions
  config/      config model, validation, load/save
  domain/      window and workspace models
  niri/        Niri IPC client, event parser, compositor state
  ui/          dock, picker, popups, settings, color picker, pick list, theme styles, shared helpers
  desktop.rs   desktop entry discovery and icon resolution/handle caches
  ipc.rs       CLI parsing and single-instance Unix socket commands
  layout.rs    layer-shell geometry, hit-testing, drag slots, input regions
  main.rs      startup entrypoint
config/        default TOML example
assets/        built-in SVG icons
vendor/        local iced_wgpu patch used by Cargo
```

## Troubleshooting

- **The dock cannot connect to Niri:** start it from inside the Niri session and check that `NIRI_SOCKET` is set. IPC event logging can help diagnose updates.
- **The dock does not appear:** check `behavior.visibility`, the trigger thickness, and whether the pointer reaches the configured dock edge. Try `"always-visible"` while diagnosing auto-hide. Run `niri-dock --show` to force it visible.
- **A config change does not load:** check the path printed at startup, TOML syntax, allowed ranges, and spelling. Unknown keys are rejected. The current settings stay active when reload fails, and Settings shows the error. Use the Settings panel to restore defaults or correct the file.
- **The selected monitor did not change:** monitor selection is applied when the dock starts; restart it after saving the connector name.
- **Renderer backend / Vulkan issues:** `behavior.renderer_backend` defaults to `"vulkan"` to avoid loading OpenGL/EGL. On systems or VMs without working Vulkan, set it to `"gl"` or `"auto"` and restart the dock (or override it at launch with `WGPU_BACKEND`).
- **Hybrid GPU selection:** the vendored renderer defaults to `PowerPreference::LowPower` to prefer an integrated GPU. If an external monitor is wired directly to a discrete GPU or you need discrete GPU rendering, launch with `WGPU_POWER_PREF=high`.
- **High memory usage from software Vulkan drivers:** on some distributions, the Vulkan loader also loads software ICDs such as Mesa Lavapipe (`lvp_icd` / `libLLVM`). To restrict loading to a single hardware driver, launch with `VK_DRIVER_FILES=/usr/share/vulkan/icd.d/<driver>.json` (for example, `intel_icd.x86_64.json` on Intel). That path is GPU- and distro-specific and disables software fallback.
- **Cargo reports a missing native library:** install the matching GLib/GIO development package and `pkg-config`, then rerun Cargo.

## Vendored Iced renderer

The root `Cargo.toml` patches `iced_wgpu` to [`vendor/iced_wgpu`](vendor/iced_wgpu). This local copy is required for the project's renderer changes. Keep its source and manifests when publishing the repository; the vendor crate's own lockfile is ignored because the root `Cargo.lock` controls this application build.

## License

This project is licensed under the MIT License. See [LICENSE](LICENSE).
