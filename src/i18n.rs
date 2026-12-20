//! Tiny built-in i18n for waynote.
//!
//! No external crate: every UI string lives here as an English/Chinese pair and
//! is exposed as a function returning `&'static str`. Language is detected once
//! at startup from `WAYNOTE_LANG` (explicit override) then `LC_ALL` /
//! `LC_MESSAGES` / `LANG`; anything starting with `zh` selects Chinese, all
//! else English.
//!
//! Fork note (LeisureLinux): upstream waynote has no i18n at all — all UI text
//! was hardcoded English. This module is the translation layer added by the fork.

use std::sync::OnceLock;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    En,
    Zh,
}

static LANG: OnceLock<Lang> = OnceLock::new();

fn is_zh(v: &str) -> bool {
    let v = v.to_ascii_lowercase();
    let v = v.trim();
    // zh, zh_CN, zh_CN.UTF-8, zh-Hans, zh-Hant …
    v.starts_with("zh")
}

fn detect() -> Lang {
    for key in ["WAYNOTE_LANG", "LC_ALL", "LC_MESSAGES", "LANG"] {
        if let Ok(v) = std::env::var(key) {
            if !v.is_empty() && !v.eq_ignore_ascii_case("C") && !v.eq_ignore_ascii_case("POSIX") {
                if is_zh(&v) {
                    return Lang::Zh;
                }
                // An explicit, non-zh WAYNOTE_LANG means the caller wants a
                // specific language; do not fall through to a zh LC_* value.
                if key == "WAYNOTE_LANG" {
                    return Lang::En;
                }
            }
        }
    }
    Lang::En
}

pub fn lang() -> Lang {
    *LANG.get_or_init(detect)
}

/// Override the language (mainly for tests). Ignored if already initialised.
#[allow(dead_code)]
pub fn set_lang(l: Lang) {
    let _ = LANG.set(l);
}

/// Pure helper: resolve a language from the given env values (for tests).
#[cfg(test)]
fn from_env<I, K, V>(vars: I) -> Lang
where
    I: IntoIterator<Item = (K, V)>,
    K: AsRef<str>,
    V: AsRef<str>,
{
    let collected: Vec<(String, String)> = vars
        .into_iter()
        .map(|(k, v)| (k.as_ref().to_string(), v.as_ref().to_string()))
        .collect();
    let get = |want: &str| {
        collected
            .iter()
            .find(|(k, _)| k == want)
            .map(|(_, v)| v.clone())
    };
    for key in ["WAYNOTE_LANG", "LC_ALL", "LC_MESSAGES", "LANG"] {
        if let Some(v) = get(key) {
            if !v.is_empty() && !v.eq_ignore_ascii_case("C") && !v.eq_ignore_ascii_case("POSIX") {
                if is_zh(&v) {
                    return Lang::Zh;
                }
                if key == "WAYNOTE_LANG" {
                    return Lang::En;
                }
            }
        }
    }
    Lang::En
}

macro_rules! dict {
    ($( $name:ident => $en:literal, $zh:literal; )*) => {
        $(
            #[allow(dead_code)]
            pub fn $name() -> &'static str {
                match lang() {
                    Lang::Zh => $zh,
                    Lang::En => $en,
                }
            }
        )*
    };
}

dict! {
    // ---- tray menu ----
    new_note           => "New note",           "新建笔记";
    show_all           => "Show all",           "显示全部";
    hide_all           => "Hide all",           "隐藏全部";
    send_all_to_back   => "Send all to back",   "全部置于底层";
    bring_all_to_front => "Bring all to front", "全部置于顶层";
    send_all_to_monitor => "Send all to monitor   →", "全部移到显示器   →";
    arrange            => "Arrange",            "排列";
    ask_before_delete  => "Ask before deleting", "删除前询问";
    quit               => "Quit",               "退出";

    // ---- note header tooltips / labels ----
    change_color       => "Change note colour", "更改便签颜色";
    copy_to_clipboard  => "Copy to clipboard",  "复制到剪贴板";
    move_to_monitor    => "Move to monitor…",   "移动到显示器…";
    delete_note        => "Delete note",        "删除便签";
    conflict_copy      => "⚠ conflict copy saved", "⚠ 冲突副本已保存";
    unroll             => "Double-click to unroll", "双击展开";
    roll_up            => "Double-click to roll up", "双击收起";
    send_to_desktop    => "Send to desktop",    "置于底层";
    bring_to_front     => "Bring to front",     "置于顶层";
    unlock_edit        => "Unlock (allow editing)", "解锁（允许编辑）";
    lock_readonly      => "Lock (read-only)",   "锁定（只读）";
    unpin              => "Unpin (unfreeze layer)", "取消固定（解冻层级）";
    pin_layer          => "Pin to current layer", "固定到当前层级";

    // ---- delete confirmation ----
    delete_question    => "Delete this note?",  "删除这个便签？";
    delete_hint        => "It will be moved to the trash.", "它将被移到回收站。";
    dont_ask_again     => "Don't ask again",    "不再询问";
    cancel             => "Cancel",             "取消";
    delete             => "Delete",             "删除";

    // ---- note defaults & edit mode pill ----
    untitled           => "Untitled",           "无标题";
    mode_view          => "● view",             "● 查看";
    mode_save          => "✓ save",             "✓ 保存";

    // ---- config errors (stderr) ----
    config_parse_err   => "Error parsing config.toml: {}", "解析 config.toml 出错：{}";
    config_read_err    => "Error reading config.toml: {}", "读取 config.toml 出错：{}";

    // ---- monitor labels ----
    left_monitor       => "Left Monitor",       "左显示器";
    right_monitor      => "Right Monitor",      "右显示器";
    left               => "Left",               "左";
    right              => "Right",              "右";

    // ---- doctor (CLI report) ----
    doctor_hint        => "hint: ",             "提示：";
    doctor_all_ok      => "\nAll critical checks passed.\n", "\n所有关键检查均已通过。\n";
    doctor_failed      => "\nOne or more checks FAILED.\n", "\n有一个或多个检查失败。\n";
    check_wayland      => "Wayland / layer-shell", "Wayland / 图层外壳";
    check_tray         => "StatusNotifier (tray)", "StatusNotifier（托盘）";
    check_systemd      => "systemd user session", "systemd 用户会话";
    wayland_ok_detail  => "WAYLAND_DISPLAY present", "WAYLAND_DISPLAY 存在";
    wayland_fail_detail => "no WAYLAND_DISPLAY (not a Wayland session?)", "未找到 WAYLAND_DISPLAY（不是 Wayland 会话？）";
    wayland_hint       => "Waynote needs a wlr-layer-shell Wayland compositor (Hyprland, Sway, …). Not supported on X11/GNOME.",
                           "Waynote 需要支持 wlr-layer-shell 的 Wayland 合成器（Hyprland、Sway 等），不支持 X11/GNOME。";
    sni_ok_detail      => "a StatusNotifierWatcher is registered", "已注册 StatusNotifierWatcher";
    sni_fail_detail    => "no StatusNotifierWatcher found", "未找到 StatusNotifierWatcher";
    sni_hint           => "The tray will be absent (non-fatal). Run a tray host (e.g. waybar's tray module). All actions still work via gapplication / WM keybind.",
                           "托盘将不可用（非致命）。请运行托盘宿主（如 waybar 的 tray 模块）。所有操作仍可通过 gapplication / 窗口管理器快捷键使用。";
    dir_writable_hint  => "Create the directory and ensure it is writable by your user.", "请创建该目录并确保当前用户可写。";
    dir_writable       => " dir writable", " 目录可写";
    label_notes        => "notes", "笔记";
    label_config       => "config", "配置";

    // ---- CLI (main.rs) ----
    doctor_title       => "waynote doctor\n", "waynote 诊断\n";
    autostart_enabled  => "autostart enabled (systemd --user)", "已启用开机自启（systemd --user）";
    autostart_disabled => "autostart disabled", "已禁用开机自启";
    installed          => "installed ", "已安装 ";
    desktop_refresh    => "Run `update-desktop-database \"$XDG_DATA_HOME/applications\"` if your launcher needs a refresh.",
                          "如果启动器需要刷新，请运行 `update-desktop-database \"$XDG_DATA_HOME/applications\"`。";
    systemd_ok_detail  => "DBUS_SESSION_BUS_ADDRESS / user bus present", "DBUS_SESSION_BUS_ADDRESS / 用户总线存在";
    systemd_fail_detail => "no systemd user session detected", "未检测到 systemd 用户会话";
    systemd_hint       => "Autostart via `waynote autostart on` needs a systemd user session; otherwise use your WM's exec-once.",
                           "通过 `waynote autostart on` 设置开机自启需要 systemd 用户会话，否则请使用窗口管理器的 exec-once。";
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_zh_from_lang() {
        assert_eq!(from_env([("LANG", "zh_CN.UTF-8")]), Lang::Zh);
        assert_eq!(from_env([("LC_MESSAGES", "zh_CN")]), Lang::Zh);
        assert_eq!(from_env([("LANG", "zh-Hans")]), Lang::Zh);
    }

    #[test]
    fn detects_en_by_default() {
        assert_eq!(from_env([("LANG", "en_US.UTF-8")]), Lang::En);
        assert_eq!(from_env([("LANG", "C")]), Lang::En);
        assert_eq!(from_env([] as [(&str, &str); 0]), Lang::En);
    }

    #[test]
    fn explicit_override_wins() {
        assert_eq!(
            from_env([("WAYNOTE_LANG", "en"), ("LANG", "zh_CN.UTF-8")]),
            Lang::En
        );
        assert_eq!(
            from_env([("WAYNOTE_LANG", "zh"), ("LANG", "en_US.UTF-8")]),
            Lang::Zh
        );
    }
}
