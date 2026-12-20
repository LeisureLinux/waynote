# Waynote (LeisureLinux fork)

Fork of `mryll/waynote` v0.1.9, adding **built-in i18n (English / 简体中文)**.

Upstream waynote has no i18n at all — every UI string was hardcoded English.
This fork introduces a tiny, dependency-free translation layer and translates
the entire user-visible surface.

## What's changed vs upstream v0.1.9

- New module `src/i18n.rs`:
  - `WAYNOTE_LANG` override (highest priority), then `LC_ALL` / `LC_MESSAGES` /
    `LANG`; any `zh*` value selects Chinese, everything else English.
  - ` Lang::En` default (no env / C / POSIX).
  - All UI strings are English/Chinese pairs behind small accessor functions.
- Translated surfaces:
  - Tray menu (New note / Show all / Hide all / Send all to back / Bring all to
    front / Send all to monitor / Arrange / Ask before deleting / Quit).
  - Note header tooltips + mode pill + conflict pill (colour, copy, move,
    delete, lock/unlock, pin/unpin, layer up/down, view/save).
  - Delete confirmation popover (prompt, hint, don't ask again, cancel, delete).
  - Default empty-note title ("Untitled" → "无标题").
  - `waynote doctor` CLI report (check names, details, hints, summary).
  - `autostart` / `install-user-assets` CLI status lines and config error text.
- Tests updated: the "Untitled" assertions now use `i18n::untitled()` so they
  pass under any locale; 293 tests pass.

## Build

Requires `gtk4`, `gtk4-layer-shell` (pkg-config), Rust 1.85+ (edition 2021).

```sh
cargo build --release
cargo test
```

On this machine `gtk4-layer-shell` is not installed system-wide; the .deb was
extracted to `/var/tmp/gtk4ls` and compiled with:

```sh
PKG_CONFIG_PATH=/var/tmp/gtk4ls/usr/lib/x86_64-linux-gnu/pkgconfig \
LIBRARY_PATH=/var/tmp/gtk4ls/usr/lib/x86_64-linux-gnu \
LD_LIBRARY_PATH=/var/tmp/gtk4ls/usr/lib/x86_64-linux-gnu \
cargo build --release
```

## Running with Chinese UI

```sh
WAYNOTE_LANG=zh_CN.UTF-8 waynote        # or just LANG=zh_CN.UTF-8
waynote doctor                           # report follows the same locale
WAYNOTE_LANG=en waynote                  # force English
```

## Version

- Upstream: v0.1.9
- This fork: **v0.1.9-i18n.1** (Cargo.toml `0.1.10`, tag `v0.1.10-i18n`)
