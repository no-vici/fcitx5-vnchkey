//! # VnCharKey for Windows
//!
//! Native Windows Vietnamese Input Method Engine powered by `vnchkey-core`.
//! Features:
//! - Low-level keyboard hook (`WH_KEYBOARD_LL`) + Mouse click reset (`WH_MOUSE_LL`)
//! - Zero-flicker Micro-Diff LCP replacement via atomic `SendInput` batches
//! - System Tray icon with Conical Hat (Nón Lá) + V/E indicator
//! - Comprehensive Tray Context Menu (Kiểu gõ, Bảng mã, Dấu mới/cũ, Chánh tả, Gõ tắt, Khôi phục Tiếng Anh, v.v.)
//! - Dialog / Text Editor integration for Macros & Custom Dictionary
//! - Escape to restore raw keystrokes & Backspace macro undo

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[cfg(windows)]
mod win_app {
    use std::cell::RefCell;
    use std::collections::HashMap;
    use std::fs;
    use std::mem::size_of;
    use std::path::PathBuf;
    use std::process::Command;
    use std::ptr::null_mut;
    use std::time::{SystemTime, UNIX_EPOCH};

    use vnchkey_core::{Charset, Engine, EngineConfig, InputMethod, ToneStyle, W2UType};
    use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM};
    use windows_sys::Win32::Graphics::Gdi::{GetStockObject, COLOR_BTNFACE, DEFAULT_GUI_FONT, HBRUSH};
    use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows_sys::Win32::System::ProcessStatus::GetModuleBaseNameW;
    use windows_sys::Win32::System::Threading::{OpenProcess, PROCESS_QUERY_INFORMATION, PROCESS_VM_READ};
    use windows_sys::Win32::UI::Accessibility::{SetWinEventHook, UnhookWinEvent, HWINEVENTHOOK};
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::*;
    use windows_sys::Win32::UI::Shell::*;
    use windows_sys::Win32::UI::WindowsAndMessaging::*;

    const WM_TRAYICON: u32 = WM_USER + 1;

    // Menu Action IDs
    const ID_TRAY_TOGGLE: usize = 1001;
    const ID_TOGGLE_PER_APP: usize = 1006;
    const ID_TOGGLE_EXCLUDE_APP: usize = 1070;

    const ID_METHOD_AUTO: usize = 1002;
    const ID_METHOD_TELEX: usize = 1003;
    const ID_METHOD_VNI: usize = 1004;
    const ID_METHOD_SIMPLETELEX: usize = 1005;

    const ID_CHARSET_NFC: usize = 1010;
    const ID_CHARSET_NFD: usize = 1011;

    const ID_TONE_MODERN: usize = 1020;
    const ID_TONE_CLASSIC: usize = 1021;

    const ID_TOGGLE_SPELLCHECK: usize = 1030;
    const ID_TOGGLE_AUTORESTORE: usize = 1031;
    const ID_TOGGLE_ESCRESTORE: usize = 1032;
    const ID_TOGGLE_BRACKET: usize = 1033;
    const ID_TOGGLE_CASE_ANCHOR: usize = 1065;
    const ID_TOGGLE_DEV_MODE: usize = 1066;
    const ID_TOGGLE_SENTENCE_MOMENTUM: usize = 1067;
    const ID_TOGGLE_FOREIGN_CONSONANTS: usize = 1080;
    const ID_TOGGLE_MATH_CONTEXT: usize = 1068;
    const ID_TOGGLE_COLLISION_VIETNAMESE: usize = 1069;
    const ID_TOGGLE_FREQUENCY_DISAMBIGUATION: usize = 1078;
    const ID_TOGGLE_MACRO: usize = 1034;
    const ID_TOGGLE_DICT: usize = 1035;
    const ID_TOGGLE_HABIT_LEARNING: usize = 1053;
    const ID_HABIT_THRESHOLD_2: usize = 1054;
    const ID_HABIT_THRESHOLD_3: usize = 1055;
    const ID_HABIT_THRESHOLD_4: usize = 1056;
    const ID_HABIT_THRESHOLD_5: usize = 1057;
    const ID_HABIT_THRESHOLD_6: usize = 1058;
    const ID_HABIT_THRESHOLD_8: usize = 1059;

    const ID_TOGGLE_QUICK_TELEX: usize = 1037;
    const ID_TOGGLE_QUICK_START: usize = 1038;
    const ID_TOGGLE_QUICK_END: usize = 1039;

    const ID_TOGGLE_AUTORUN: usize = 1036;

    const ID_SHORTCUT_CTRL_SHIFT: usize = 1040;
    const ID_SHORTCUT_ALT_Z: usize = 1041;
    const ID_SHORTCUT_CTRL_SPACE: usize = 1042;
    const ID_SHORTCUT_WIN_SPACE: usize = 1043;
    const ID_SHORTCUT_DISABLED: usize = 1044;
    const ID_SHORTCUT_RECORD: usize = 1045;

    const ID_FLIP_CTRL_SHIFT_Z: usize = 1060;
    const ID_FLIP_ALT_X: usize = 1061;
    const ID_FLIP_CTRL_ALT_Z: usize = 1062;
    const ID_FLIP_DISABLED: usize = 1063;
    const ID_FLIP_RECORD: usize = 1064;

    const ID_ADD_MACRO: usize = 1049;
    const ID_OPEN_MACROS: usize = 1050;
    const ID_OPEN_DICT: usize = 1051;
    const ID_RELOAD_FILES: usize = 1052;
    const ID_OPEN_SETTINGS: usize = 1079;

    type HANDLE = *mut std::ffi::c_void;
    const WM_APP_RELOAD_MACROS: u32 = 0x8002;
    const WM_APP_RELOAD_CONFIG: u32 = 0x8003;
    const FILE_NOTIFY_CHANGE_FILE_NAME: u32 = 0x00000001;
    const FILE_NOTIFY_CHANGE_SIZE: u32 = 0x00000008;
    const FILE_NOTIFY_CHANGE_LAST_WRITE: u32 = 0x00000010;
    const INFINITE: u32 = 0xFFFFFFFF;

    #[link(name = "kernel32")]
    extern "system" {
        fn FindFirstChangeNotificationW(
            lpPathName: *const u16,
            bWatchSubtree: i32,
            dwNotifyFilter: u32,
        ) -> HANDLE;
        fn FindNextChangeNotification(hChangeHandle: HANDLE) -> i32;
        fn WaitForSingleObject(hHandle: HANDLE, dwMilliseconds: u32) -> u32;
        fn GlobalLock(hMem: HANDLE) -> *mut std::ffi::c_void;
        fn GlobalUnlock(hMem: HANDLE) -> i32;
    }

    #[link(name = "user32")]
    extern "system" {
        fn OpenClipboard(hWndNewOwner: HWND) -> i32;
        fn CloseClipboard() -> i32;
        fn GetClipboardData(uFormat: u32) -> HANDLE;
    }
    const CF_UNICODETEXT: u32 = 13;

    const ID_ABOUT: usize = 1073;
    const ID_LIVE_INSPECTOR: usize = 1074;
    const ID_TOGGLE_TRACE_LOG: usize = 1075;
    const ID_EXPORT_DEBUG_LOGS: usize = 1076;
    const ID_ALLOW_VIETNAMESE_IN_BACKTICK: usize = 1077;
    const ID_CHECK_UPDATE: usize = 1071;
    const ID_RESET_DEFAULTS: usize = 1072;

    const ID_TRAY_EXIT: usize = 1099;

    /// Magic tag in `dwExtraInfo` so our hook ignores synthetic keystrokes injected by `VnCharKey`.
    const VNCHARKEY_INJECTED_TAG: usize = 0x564E_4348;

    #[derive(Debug, Clone, PartialEq, Eq)]
    struct CustomShortcut {
        ctrl: bool,
        shift: bool,
        alt: bool,
        win: bool,
        /// Virtual Key code (e.g. 'Z' as u16, VK_SPACE, etc.).
        /// If 0, it means a modifier-only chord (e.g. Ctrl + Shift, Alt + Shift).
        key_code: u16,
        display_name: String,
    }

    impl Default for CustomShortcut {
        fn default() -> Self {
            Self {
                ctrl: true,
                shift: true,
                alt: false,
                win: false,
                key_code: 0,
                display_name: "Ctrl + Shift".to_string(),
            }
        }
    }

    impl CustomShortcut {
        fn disabled() -> Self {
            Self {
                ctrl: false,
                shift: false,
                alt: false,
                win: false,
                key_code: 0,
                display_name: "Đã tắt phím tắt".to_string(),
            }
        }

        fn is_disabled(&self) -> bool {
            !self.ctrl && !self.shift && !self.alt && !self.win && self.key_code == 0
        }

        fn from_modifiers_and_key(ctrl: bool, shift: bool, alt: bool, win: bool, vk: u16) -> Self {
            let mut parts = Vec::new();
            if ctrl { parts.push("Ctrl"); }
            if alt { parts.push("Alt"); }
            if shift { parts.push("Shift"); }
            if win { parts.push("Win"); }

            let name = if vk != 0 {
                let key_name = match vk {
                    VK_SPACE => "Space".to_string(),
                    VK_ESCAPE => "Esc".to_string(),
                    VK_TAB => "Tab".to_string(),
                    VK_OEM_3 => "~ (Tilde)".to_string(),
                    0x30..=0x39 => ((vk as u8) as char).to_string(),
                    0x41..=0x5A => ((vk as u8) as char).to_string(),
                    VK_F1..=VK_F24 => format!("F{}", vk - VK_F1 + 1),
                    _ => format!("Key_{}", vk),
                };
                parts.push(&key_name);
                parts.join(" + ")
            } else if !parts.is_empty() {
                format!("{} (Nhấn rồi thả)", parts.join(" + "))
            } else {
                "Đã tắt phím tắt".to_string()
            };

            Self {
                ctrl,
                shift,
                alt,
                win,
                key_code: vk,
                display_name: name,
            }
        }
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    enum RecordingMode {
        None,
        ToggleShortcut,
        FlipShortcut,
    }

    struct AppState {
        engine: Engine,
        enabled: bool,
        method: InputMethod,
        charset: Charset,
        tone_style: ToneStyle,
        spell_check: bool,
        auto_restore: bool,
        esc_restore: bool,
        bracket_transform: bool,
        macro_enabled: bool,
        dict_enabled: bool,
        per_app: bool,
        app_states: HashMap<String, bool>,
        current_app: String,
        shortcut: CustomShortcut,
        flip_shortcut: CustomShortcut,
        case_converter_shortcut: String,
        excluded_apps: Vec<String>,
        recording_mode: RecordingMode,
        hwnd: HWND,
        macro_dlg_hwnd: HWND,
        about_dlg_hwnd: HWND,
        last_macros_mtime: Option<std::time::SystemTime>,
        chord_armed: bool,
        other_key_during_chord: bool,
        tracing_enabled: bool,
        caret_back: usize,
        trace_log: std::collections::VecDeque<String>,
    }

    thread_local! {
        static STATE: RefCell<AppState> = RefCell::new({
            let def_cfg = EngineConfig::default();
            AppState {
                engine: Engine::new(def_cfg.clone()),
                enabled: true,
                method: def_cfg.method,
                charset: def_cfg.charset,
                tone_style: def_cfg.tone_style,
                spell_check: def_cfg.spell_check,
                auto_restore: def_cfg.auto_restore_english,
                esc_restore: false,
                bracket_transform: def_cfg.bracket_transform,
                macro_enabled: def_cfg.enable_macro,
                dict_enabled: def_cfg.enable_dictionary,
                per_app: true,
            app_states: HashMap::new(),
            current_app: String::new(),
            shortcut: CustomShortcut::default(),
            flip_shortcut: CustomShortcut::from_modifiers_and_key(true, true, false, false, 0x5A),
            case_converter_shortcut: "Ctrl+Shift+U".to_string(),
            excluded_apps: vec![
                "League of Legends.exe".to_string(),
                "VALORANT-Win64-Shipping.exe".to_string(),
                "cs2.exe".to_string(),
            ],
            recording_mode: RecordingMode::None,
            hwnd: null_mut(),
            macro_dlg_hwnd: null_mut(),
            about_dlg_hwnd: null_mut(),
            last_macros_mtime: None,
            chord_armed: false,
            other_key_during_chord: false,
            tracing_enabled: false,
            caret_back: 0,
            trace_log: std::collections::VecDeque::with_capacity(200),
        }});
    }

    fn read_win32_clipboard_text() -> String {
        unsafe {
            if OpenClipboard(null_mut()) == 0 {
                return String::new();
            }
            let mut result = String::new();
            let h_data = GetClipboardData(CF_UNICODETEXT);
            if !h_data.is_null() {
                let ptr = GlobalLock(h_data) as *const u16;
                if !ptr.is_null() {
                    let mut len = 0usize;
                    while len < 65536 && *ptr.add(len) != 0 {
                        len += 1;
                    }
                    let slice = std::slice::from_raw_parts(ptr, len);
                    result = String::from_utf16_lossy(slice);
                    GlobalUnlock(h_data);
                }
            }
            CloseClipboard();
            result
        }
    }

    fn now_ms() -> f64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs_f64() * 1000.0)
            .unwrap_or(0.0)
    }

    fn to_wstring(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    fn config_dir() -> PathBuf {
        // Chế độ 100% Portable: Luôn lưu toàn bộ cấu hình (config.conf, macros.conf,
        // dictionary.conf, habit.log) ngay trong thư mục chứa file VnCharKey.exe
        if let Ok(exe_path) = std::env::current_exe() {
            if let Some(exe_dir) = exe_path.parent() {
                return exe_dir.to_path_buf();
            }
        }
        PathBuf::from(".")
    }

    fn macros_path() -> PathBuf {
        config_dir().join("macros.conf")
    }

    fn dict_path() -> PathBuf {
        config_dir().join("dictionary.conf")
    }

    fn habit_log_path() -> PathBuf {
        config_dir().join("habit.log")
    }

    fn config_path() -> PathBuf {
        config_dir().join("config.conf")
    }

    fn ensure_config_files() {
        let dir = config_dir();
        let _ = fs::create_dir_all(&dir);

        let c_path = config_path();
        if !c_path.exists() {
            let default_cfg = "# VnCharKey Windows Configuration\n\
                               method=auto\n\
                               charset=unicode\n\
                               tone_style=classic\n\
                               spell_check=true\n\
                               auto_restore=true\n\
                               esc_restore=false\n\
                               bracket_transform=false\n\
                               allow_foreign_consonants=true\n\
                               quick_telex=false\n\
                               quick_start_consonant=false\n\
                               quick_end_consonant=false\n\
                               macro_enabled=true\n\
                               dict_enabled=true\n\
                               learn_habits=false\n\
                               habit_threshold=0\n\
                               initial_case_anchor=false\n\
                               per_app=true\n\
                               ctrl=true\n\
                               shift=true\n\
                               alt=false\n\
                               win=false\n\
                               vk=0\n\
                               flip_ctrl=true\n\
                               flip_shift=true\n\
                               flip_alt=false\n\
                               flip_win=false\n\
                               flip_vk=90\n";
            let _ = fs::write(&c_path, default_cfg);
        }

        let m_path = macros_path();
        if !m_path.exists() {
            let _ = fs::write(&m_path, vnchkey_core::presets::DEFAULT_MACRO_CONTENT);
        }

        let d_path = dict_path();
        if !d_path.exists() {
            let default_dict = "# Tu Dien Ca Nhan (English / Bypass Words)\n\
                                # Moi tu mot dong\n\
                                windows\n\
                                visualstudio\n\
                                code\n\
                                rust\n\
                                github\n\
                                powershell\n";
            let _ = fs::write(&d_path, default_dict);
        }
    }

    fn default_flip_shortcut() -> CustomShortcut {
        CustomShortcut::from_modifiers_and_key(true, true, false, false, 0x5A) // Ctrl + Shift + Z
    }

    fn load_shortcut_config() -> (CustomShortcut, CustomShortcut) {
        let path = config_path();
        if let Ok(content) = fs::read_to_string(&path) {
            let mut ctrl = false;
            let mut shift = false;
            let mut alt = false;
            let mut win = false;
            let mut vk: u16 = 0;

            let mut flip_ctrl = true;
            let mut flip_shift = true;
            let mut flip_alt = false;
            let mut flip_win = false;
            let mut flip_vk: u16 = 0x5A; // default 'Z'
            let mut has_flip_keys = false;

            for line in content.lines() {
                let trimmed = line.trim();
                if trimmed.is_empty() || trimmed.starts_with('#') {
                    continue;
                }
                if let Some((k, v)) = trimmed.split_once('=') {
                    let k = k.trim().to_lowercase();
                    let v = v.trim().to_lowercase();
                    match k.as_str() {
                        "ctrl" => ctrl = v == "true" || v == "1",
                        "shift" => shift = v == "true" || v == "1",
                        "alt" => alt = v == "true" || v == "1",
                        "win" => win = v == "true" || v == "1",
                        "vk" => vk = v.parse::<u16>().unwrap_or(0),
                        "flip_ctrl" => { flip_ctrl = v == "true" || v == "1"; has_flip_keys = true; }
                        "flip_shift" => { flip_shift = v == "true" || v == "1"; has_flip_keys = true; }
                        "flip_alt" => { flip_alt = v == "true" || v == "1"; has_flip_keys = true; }
                        "flip_win" => { flip_win = v == "true" || v == "1"; has_flip_keys = true; }
                        "flip_vk" => { flip_vk = v.parse::<u16>().unwrap_or(0); has_flip_keys = true; }
                        _ => {}
                    }
                }
            }
            let sc = if !ctrl && !shift && !alt && !win && vk == 0 {
                CustomShortcut::disabled()
            } else {
                CustomShortcut::from_modifiers_and_key(ctrl, shift, alt, win, vk)
            };

            let flip_sc = if !has_flip_keys {
                default_flip_shortcut()
            } else if !flip_ctrl && !flip_shift && !flip_alt && !flip_win && flip_vk == 0 {
                CustomShortcut::disabled()
            } else {
                CustomShortcut::from_modifiers_and_key(flip_ctrl, flip_shift, flip_alt, flip_win, flip_vk)
            };

            (sc, flip_sc)
        } else {
            (CustomShortcut::default(), default_flip_shortcut())
        }
    }

    fn load_full_config(st: &mut AppState) {
        let path = config_path();
        if let Ok(content) = fs::read_to_string(&path) {
            let mut debug_logging_enabled = false;
            let mut custom_debug_log_path = String::new();
            for line in content.lines() {
                let trimmed = line.trim();
                if trimmed.is_empty() || trimmed.starts_with('#') {
                    continue;
                }
                if let Some((k, v_raw)) = trimmed.split_once('=') {
                    let k = k.trim().to_lowercase();
                    let v = v_raw.trim().to_lowercase();
                    match k.as_str() {
                        "method" => {
                            match v.as_str() {
                                "telex" => {
                                    st.method = InputMethod::Telex;
                                    st.engine.set_method(InputMethod::Telex);
                                }
                                "vni" => {
                                    st.method = InputMethod::Vni;
                                    st.engine.set_method(InputMethod::Vni);
                                }
                                "simpletelex" | "simple_telex" => {
                                    st.method = InputMethod::SimpleTelex;
                                    st.engine.set_method(InputMethod::SimpleTelex);
                                }
                                _ => {
                                    st.method = InputMethod::Auto;
                                    st.engine.set_method(InputMethod::Auto);
                                }
                            }
                        }
                        "charset" => {
                            if v == "composite" || v == "nfd" {
                                st.charset = Charset::UnicodeComposite;
                                st.engine.set_charset(Charset::UnicodeComposite);
                            } else {
                                st.charset = Charset::Unicode;
                                st.engine.set_charset(Charset::Unicode);
                            }
                        }
                        "tone_style" => {
                            if v == "modern" {
                                st.tone_style = ToneStyle::Modern;
                                st.engine.set_tone_style(ToneStyle::Modern);
                            } else {
                                st.tone_style = ToneStyle::Classic;
                                st.engine.set_tone_style(ToneStyle::Classic);
                            }
                        }
                        "spell_check" => {
                            let val = v == "true" || v == "1";
                            st.spell_check = val;
                            st.engine.set_spell_check(val);
                        }
                        "auto_restore" => {
                            let val = v == "true" || v == "1";
                            st.auto_restore = val;
                            st.engine.set_auto_restore_english(val);
                        }
                        "esc_restore" => {
                            st.esc_restore = v == "true" || v == "1";
                        }
                        "bracket_transform" => {
                            let val = v == "true" || v == "1";
                            st.bracket_transform = val;
                            st.engine.set_bracket_transform(val);
                        }
                        "quick_telex" => {
                            st.engine.set_quick_telex(v == "true" || v == "1");
                        }
                        "quick_start_consonant" => {
                            st.engine.set_quick_start_consonant(v == "true" || v == "1");
                        }
                        "quick_end_consonant" => {
                            st.engine.set_quick_end_consonant(v == "true" || v == "1");
                        }
                        "macro_enabled" => {
                            let val = v == "true" || v == "1";
                            st.macro_enabled = val;
                            st.engine.set_enable_macro(val);
                        }
                        "dict_enabled" => {
                            let val = v == "true" || v == "1";
                            st.dict_enabled = val;
                            st.engine.set_enable_dictionary(val);
                        }
                        "learn_habits" | "habit_learning" => {
                            let val = v == "true" || v == "1";
                            st.engine.set_habit_learning_enabled(val);
                        }
                        "habit_threshold" => {
                            let val = v.parse::<u32>().unwrap_or(4).max(1);
                            st.engine.set_habit_promote_threshold(val);
                        }
                        "case_converter_shortcut" => {
                            st.case_converter_shortcut = v.to_string();
                        }
                        "excluded_apps" => {
                            st.excluded_apps = v
                                .split(',')
                                .map(|s| s.trim().to_string())
                                .filter(|s| !s.is_empty())
                                .collect();
                        }
                        "initial_case_anchor" => {
                            let val = v == "true" || v == "1";
                            st.engine.set_initial_case_anchor(val);
                        }
                        "developer_mode" => {
                            let val = v != "false" && v != "0";
                            st.engine.set_developer_mode(val);
                        }
                        "sentence_momentum" => {
                            let val = v == "true" || v == "1";
                            st.engine.set_sentence_momentum(val);
                        }
                        "allow_foreign_consonants" => {
                            let val = v == "true" || v == "1";
                            st.engine.set_allow_foreign_consonants(val);
                        }
                        "w_non_start" => {
                            let val = v == "true" || v == "1";
                            st.engine.set_type_w_to_u(if val {
                                W2UType::NonStart
                            } else {
                                W2UType::Disabled
                            });
                        }
                        "math_context" => {
                            let val = v == "true" || v == "1";
                            st.engine.set_math_context(val);
                        }
                        "collision_prefers_vietnamese" => {
                            let val = v == "true" || v == "1";
                            st.engine.set_collision_prefers_vietnamese(val);
                        }
                        "frequency_disambiguation" => {
                            let val = v == "true" || v == "1";
                            st.engine.set_frequency_disambiguation(val);
                        }
                        "auto_space_after_punctuation" => {
                            let val = v == "true" || v == "1";
                            st.engine.set_auto_space_after_punctuation(val);
                        }
                        "auto_capitalize" => {
                            let val = v == "true" || v == "1";
                            st.engine.set_auto_capitalize(val);
                        }
                        "debug_logging" => {
                            debug_logging_enabled = v == "true" || v == "1";
                        }
                        "debug_log_path" => {
                            custom_debug_log_path = v_raw.trim().to_string();
                        }
                        "user_vietnamese_words" => {
                            let words: Vec<String> = v
                                .split(',')
                                .map(|s| s.trim().to_lowercase())
                                .filter(|s| !s.is_empty())
                                .collect();
                            st.engine.set_user_vietnamese_words(words);
                        }
                        "backspace_by_syllable" => {
                            let val = v == "true" || v == "1";
                            st.engine.set_backspace_by_syllable(val);
                        }
                        "macro_preview" => {
                            let val = v == "true" || v == "1";
                            st.engine.set_macro_preview(val);
                        }
                        "per_app" => {
                            st.per_app = v == "true" || v == "1";
                        }
                        _ => {}
                    }
                }
            }
            if debug_logging_enabled {
                let log_path = if custom_debug_log_path.is_empty() {
                    config_dir().join("vnchkey-debug.log")
                } else {
                    PathBuf::from(&custom_debug_log_path)
                };
                st.engine
                    .attach_file_logger(&log_path.to_string_lossy(), 2 * 1024 * 1024);
            } else {
                st.engine.detach_file_logger();
            }
        }
    }

    fn save_app_config(st: &AppState) {
        let path = config_path();
        let method_str = match st.method {
            InputMethod::Auto => "auto",
            InputMethod::Telex => "telex",
            InputMethod::Vni => "vni",
            InputMethod::SimpleTelex => "simpletelex",
        };
        let charset_str = match st.charset {
            Charset::Unicode => "unicode",
            Charset::UnicodeComposite => "composite",
        };
        let tone_str = match st.tone_style {
            ToneStyle::Modern => "modern",
            ToneStyle::Classic => "classic",
        };

        let content = format!(
            "# VnCharKey Windows Configuration\n\
             method={}\n\
             charset={}\n\
             tone_style={}\n\
             spell_check={}\n\
             auto_restore={}\n\
             esc_restore={}\n\
             bracket_transform={}\n\
             quick_telex={}\n\
             quick_start_consonant={}\n\
             quick_end_consonant={}\n\
             macro_enabled={}\n\
             dict_enabled={}\n\
             learn_habits={}\n\
             habit_threshold={}\n\
             initial_case_anchor={}\n\
             developer_mode={}\n\
             allow_vietnamese_in_backtick={}\n\
             sentence_momentum={}\n\
             allow_foreign_consonants={}\n\
             w_non_start={}\n\
             math_context={}\n\
             collision_prefers_vietnamese={}\n\
             frequency_disambiguation={}\n\
             auto_space_after_punctuation={}\n\
             auto_capitalize={}\n\
             user_vietnamese_words={}\n\
             backspace_by_syllable={}\n\
             macro_preview={}\n\
             per_app={}\n\
             ctrl={}\n\
             shift={}\n\
             alt={}\n\
             win={}\n\
             vk={}\n\
             flip_ctrl={}\n\
             flip_shift={}\n\
             flip_alt={}\n\
             flip_win={}\n\
             flip_vk={}\n\
             case_converter_shortcut={}\n\
             excluded_apps={}\n",
            method_str,
            charset_str,
            tone_str,
            st.spell_check,
            st.auto_restore,
            st.esc_restore,
            st.bracket_transform,
            st.engine.quick_telex(),
            st.engine.quick_start_consonant(),
            st.engine.quick_end_consonant(),
            st.macro_enabled,
            st.dict_enabled,
            st.engine.habit_learning_enabled(),
            st.engine.habit_promote_threshold(),
            st.engine.initial_case_anchor(),
            st.engine.developer_mode(),
            st.engine.allow_vietnamese_in_backtick(),
            st.engine.sentence_momentum(),
            st.engine.allow_foreign_consonants(),
            st.engine.config().type_w_to_u == W2UType::NonStart,
            st.engine.math_context(),
            st.engine.collision_prefers_vietnamese(),
            st.engine.frequency_disambiguation(),
            st.engine.auto_space_after_punctuation(),
            st.engine.auto_capitalize(),
            st.engine.user_vietnamese_words().join(","),
            st.engine.backspace_by_syllable(),
            st.engine.macro_preview(),
            st.per_app,
            st.shortcut.ctrl, st.shortcut.shift, st.shortcut.alt, st.shortcut.win, st.shortcut.key_code,
            st.flip_shortcut.ctrl, st.flip_shortcut.shift, st.flip_shortcut.alt, st.flip_shortcut.win, st.flip_shortcut.key_code,
            st.case_converter_shortcut,
            st.excluded_apps.join(",")
        );
        let _ = fs::write(&path, content);
    }

    fn save_shortcut_config(sc: &CustomShortcut, flip_sc: &CustomShortcut) {
        STATE.with(|s| {
            if let Ok(mut st) = s.try_borrow_mut() {
                st.shortcut = sc.clone();
                st.flip_shortcut = flip_sc.clone();
                save_app_config(&st);
            }
        });
    }

    fn reload_files(engine: &mut Engine) {
        let m_path = macros_path();
        let d_path = dict_path();
        let h_path = habit_log_path();
        if let Some(p) = m_path.to_str() {
            engine.load_macros_from_file(p);
        }
        if let Some(p) = d_path.to_str() {
            engine.load_dictionary_from_file(p);
        }
        if let Some(p) = h_path.to_str() {
            engine.set_habit_log_path(p);
        }
    }

    type HKEY = *mut std::ffi::c_void;
    const HKEY_CURRENT_USER: HKEY = 0x80000001u32 as usize as HKEY;
    const KEY_READ: u32 = 0x20019;
    const KEY_SET_VALUE: u32 = 0x0002;
    const REG_SZ: u32 = 1;

    #[link(name = "advapi32")]
    extern "system" {
        fn RegOpenKeyExW(
            hKey: HKEY,
            lpSubKey: *const u16,
            ulOptions: u32,
            samDesired: u32,
            phkResult: *mut HKEY,
        ) -> i32;
        fn RegQueryValueExW(
            hKey: HKEY,
            lpValueName: *const u16,
            lpReserved: *const u32,
            lpType: *mut u32,
            lpData: *mut u8,
            lpcbData: *mut u32,
        ) -> i32;
        fn RegSetValueExW(
            hKey: HKEY,
            lpValueName: *const u16,
            Reserved: u32,
            dwType: u32,
            lpData: *const u8,
            cbData: u32,
        ) -> i32;
        fn RegDeleteValueW(hKey: HKEY, lpValueName: *const u16) -> i32;
        fn RegCloseKey(hKey: HKEY) -> i32;
    }

    fn is_autorun_enabled() -> bool {
        // Pure Win32 Registry API (zero reg.exe subprocess invocation, 0ms, 100% portable)
        let subkey = to_wstring(r"Software\Microsoft\Windows\CurrentVersion\Run");
        let val_name = to_wstring("VnCharKey");
        let mut hkey: HKEY = null_mut();
        unsafe {
            if RegOpenKeyExW(HKEY_CURRENT_USER, subkey.as_ptr(), 0, KEY_READ, &mut hkey) == 0 {
                let mut val_type = 0u32;
                let mut data_len = 0u32;
                let status = RegQueryValueExW(
                    hkey,
                    val_name.as_ptr(),
                    null_mut(),
                    &mut val_type,
                    null_mut(),
                    &mut data_len,
                );
                RegCloseKey(hkey);
                return status == 0;
            }
        }
        false
    }

    fn set_autorun_enabled(enable: bool) {
        // Pure Win32 Registry API (zero reg.exe subprocess invocation, 0ms, 100% portable)
        let subkey = to_wstring(r"Software\Microsoft\Windows\CurrentVersion\Run");
        let val_name = to_wstring("VnCharKey");
        let mut hkey: HKEY = null_mut();
        unsafe {
            if RegOpenKeyExW(HKEY_CURRENT_USER, subkey.as_ptr(), 0, KEY_SET_VALUE, &mut hkey) == 0 {
                if enable {
                    if let Ok(exe_path) = std::env::current_exe() {
                        let quoted = format!("\"{}\"", exe_path.to_string_lossy());
                        let val_data = to_wstring(&quoted);
                        let cb_data = (val_data.len() * 2) as u32;
                        let _ = RegSetValueExW(
                            hkey,
                            val_name.as_ptr(),
                            0,
                            REG_SZ,
                            val_data.as_ptr() as *const u8,
                            cb_data,
                        );
                    }
                } else {
                    let _ = RegDeleteValueW(hkey, val_name.as_ptr());
                }
                RegCloseKey(hkey);
            }
        }
    }

    fn open_file_in_notepad(path: PathBuf) {
        let _ = Command::new("notepad.exe").arg(path).spawn();
    }

    const SETTINGS_CLASS: &str = "VnCharKeySettingsClass";

    // Settings control IDs
    const SID_METHOD: i32 = 2001;
    const SID_CHARSET: i32 = 2002;
    const SID_TONE: i32 = 2003;
    const SID_SPELL: i32 = 2010;
    const SID_AUTORESTORE: i32 = 2011;
    const SID_ESCRESTORE: i32 = 2012;
    const SID_BRACKET: i32 = 2013;
    const SID_QUICK_TELEX: i32 = 2014;
    const SID_QUICK_START: i32 = 2015;
    const SID_QUICK_END: i32 = 2016;
    const SID_MACRO: i32 = 2017;
    const SID_DICT: i32 = 2018;
    const SID_HABIT: i32 = 2019;
    const SID_PER_APP: i32 = 2020;
    const SID_AUTO_SPACE: i32 = 2021;
    const SID_AUTO_CAP: i32 = 2022;
    const SID_CASE_ANCHOR: i32 = 2023;
    const SID_MOMENTUM: i32 = 2024;
    const SID_FOREIGN_CONSONANTS: i32 = 2099;
    const SID_MATH: i32 = 2025;
    const SID_COLLISION_VN: i32 = 2029;
    const SID_FREQ_DISAMBIG: i32 = 2031;
    const SID_BACKSPACE_SYL: i32 = 2026;
    const SID_MACRO_PREVIEW: i32 = 2027;
    const SID_DEV_MODE: i32 = 2028;
    const SID_W_NON_START: i32 = 2032;
    const SID_HABIT_THRESHOLD: i32 = 2030;
    const SID_SAVE: i32 = 2100;
    const SID_OPEN_CONFIG: i32 = 2101;
    const SID_OPEN_MACROS: i32 = 2102;
    const SID_OPEN_DICT: i32 = 2103;

    struct SettingsControls {
        method: HWND,
        charset: HWND,
        tone: HWND,
        habit_threshold: HWND,
        checks: Vec<(i32, HWND)>,
    }

    thread_local! {
        static SETTINGS_CTLS: RefCell<Option<SettingsControls>> = const { RefCell::new(None) };
    }

    fn read_config_map() -> HashMap<String, String> {
        let mut map = HashMap::new();
        let path = config_path();
        if let Ok(content) = fs::read_to_string(&path) {
            for line in content.lines() {
                let trimmed = line.trim();
                if trimmed.is_empty() || trimmed.starts_with('#') { continue; }
                if let Some((k, v)) = trimmed.split_once('=') {
                    map.insert(k.trim().to_lowercase(), v.trim().to_string());
                }
            }
        }
        map
    }

    fn cfg_bool(map: &HashMap<String, String>, key: &str, default: bool) -> bool {
        match map.get(key).map(|s| s.to_lowercase()) {
            Some(v) => v == "true" || v == "1",
            None => default,
        }
    }

    fn cfg_str<'a>(map: &'a HashMap<String, String>, key: &str, default: &'a str) -> &'a str {
        map.get(key).map(|s| s.as_str()).unwrap_or(default)
    }

    unsafe fn set_check(hwnd: HWND, checked: bool) {
        SendMessageW(hwnd, BM_SETCHECK, if checked { 1 } else { 0 } as WPARAM, 0);
    }

    unsafe fn get_check(hwnd: HWND) -> bool {
        SendMessageW(hwnd, BM_GETCHECK, 0, 0) == 1
    }

    unsafe fn combo_add(hwnd: HWND, text: &str) {
        let w = to_wstring(text);
        SendMessageW(hwnd, CB_ADDSTRING, 0, w.as_ptr() as LPARAM);
    }

    unsafe fn combo_set(hwnd: HWND, idx: usize) {
        SendMessageW(hwnd, CB_SETCURSEL, idx, 0);
    }

    unsafe fn combo_get(hwnd: HWND) -> usize {
        let r = SendMessageW(hwnd, CB_GETCURSEL, 0, 0);
        if r < 0 { 0 } else { r as usize }
    }

    unsafe fn create_label(parent: HWND, hinst: windows_sys::Win32::Foundation::HINSTANCE, text: &str, x: i32, y: i32, w: i32, h: i32) -> HWND {
        CreateWindowExW(0, to_wstring("STATIC").as_ptr(), to_wstring(text).as_ptr(),
            WS_CHILD | WS_VISIBLE, x, y, w, h, parent, null_mut(), hinst, null_mut())
    }

    unsafe fn create_checkbox(parent: HWND, hinst: windows_sys::Win32::Foundation::HINSTANCE, text: &str, id: i32, x: i32, y: i32, w: i32, h: i32) -> HWND {
        CreateWindowExW(0, to_wstring("BUTTON").as_ptr(), to_wstring(text).as_ptr(),
            WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_AUTOCHECKBOX as u32,
            x, y, w, h, parent, id as *mut _, hinst, null_mut())
    }

    unsafe fn create_combo(parent: HWND, hinst: windows_sys::Win32::Foundation::HINSTANCE, id: i32, x: i32, y: i32, w: i32, h: i32) -> HWND {
        CreateWindowExW(0, to_wstring("COMBOBOX").as_ptr(), null_mut(),
            WS_CHILD | WS_VISIBLE | WS_TABSTOP | CBS_DROPDOWNLIST as u32 | WS_VSCROLL,
            x, y, w, h, parent, id as *mut _, hinst, null_mut())
    }

    unsafe fn create_button(parent: HWND, hinst: windows_sys::Win32::Foundation::HINSTANCE, text: &str, id: i32, x: i32, y: i32, w: i32, h: i32) -> HWND {
        CreateWindowExW(0, to_wstring("BUTTON").as_ptr(), to_wstring(text).as_ptr(),
            WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_PUSHBUTTON as u32,
            x, y, w, h, parent, id as *mut _, hinst, null_mut())
    }

    unsafe fn notify_running_instance_reload() {
        let class = to_wstring("VnCharKeyHiddenWindowClass");
        let title = to_wstring("VnCharKey");
        let hwnd = FindWindowW(class.as_ptr(), title.as_ptr());
        if !hwnd.is_null() {
            PostMessageW(hwnd, WM_APP_RELOAD_CONFIG, 0, 0);
        }
    }

    unsafe fn save_settings_from_ui(hwnd: HWND) {
        let (values, checks) = SETTINGS_CTLS.with(|c| {
            let b = c.borrow();
            let Some(ctls) = b.as_ref() else { return (None, Vec::new()); };
            let method_idx = combo_get(ctls.method);
            let charset_idx = combo_get(ctls.charset);
            let tone_idx = combo_get(ctls.tone);
            let habit_idx = combo_get(ctls.habit_threshold);
            let checks: Vec<(i32, bool)> = ctls.checks.iter().map(|(id, h)| (*id, get_check(*h))).collect();
            (Some((method_idx, charset_idx, tone_idx, habit_idx)), checks)
        });
        let Some((method_idx, charset_idx, tone_idx, habit_idx)) = values else { return; };

        let mut map = read_config_map();
        let method = ["auto", "telex", "vni", "simpletelex"].get(method_idx).copied().unwrap_or("auto");
        let charset = ["unicode", "composite"].get(charset_idx).copied().unwrap_or("unicode");
        let tone = ["classic", "modern"].get(tone_idx).copied().unwrap_or("classic");
        let habit = ["2", "3", "4", "5", "6", "8"].get(habit_idx).copied().unwrap_or("4");
        map.insert("method".into(), method.into());
        map.insert("charset".into(), charset.into());
        map.insert("tone_style".into(), tone.into());
        map.insert("habit_threshold".into(), habit.into());

        for (id, checked) in checks {
            let key = match id {
                SID_SPELL => "spell_check",
                SID_AUTORESTORE => "auto_restore",
                SID_ESCRESTORE => "esc_restore",
                SID_BRACKET => "bracket_transform",
                SID_QUICK_TELEX => "quick_telex",
                SID_QUICK_START => "quick_start_consonant",
                SID_QUICK_END => "quick_end_consonant",
                SID_MACRO => "macro_enabled",
                SID_DICT => "dict_enabled",
                SID_HABIT => "learn_habits",
                SID_PER_APP => "per_app",
                SID_AUTO_SPACE => "auto_space_after_punctuation",
                SID_AUTO_CAP => "auto_capitalize",
                SID_CASE_ANCHOR => "initial_case_anchor",
                SID_MOMENTUM => "sentence_momentum",
                SID_FOREIGN_CONSONANTS => "allow_foreign_consonants",
                SID_W_NON_START => "w_non_start",
                SID_MATH => "math_context",
                SID_COLLISION_VN => "collision_prefers_vietnamese",
                SID_FREQ_DISAMBIG => "frequency_disambiguation",
                SID_BACKSPACE_SYL => "backspace_by_syllable",
                SID_MACRO_PREVIEW => "macro_preview",
                SID_DEV_MODE => "developer_mode",
                _ => continue,
            };
            map.insert(key.into(), if checked { "true".into() } else { "false".into() });
        }

        // Preserve keys not managed by this simple UI
        let path = config_path();
        let mut out = String::from("# VnCharKey Windows Configuration\n");
        // Write managed keys in stable order
        let ordered = [
            "method","charset","tone_style","spell_check","auto_restore","esc_restore","bracket_transform",
            "quick_telex","quick_start_consonant","quick_end_consonant","macro_enabled","dict_enabled",
            "learn_habits","habit_threshold","initial_case_anchor","developer_mode","allow_vietnamese_in_backtick",
            "sentence_momentum","allow_foreign_consonants","w_non_start","math_context","collision_prefers_vietnamese","frequency_disambiguation","auto_space_after_punctuation","auto_capitalize",
            "user_vietnamese_words","backspace_by_syllable","macro_preview","per_app",
            "ctrl","shift","alt","win","vk","flip_ctrl","flip_shift","flip_alt","flip_win","flip_vk",
            "case_converter_shortcut","excluded_apps",
        ];
        let mut written = std::collections::HashSet::new();
        for k in ordered {
            if let Some(v) = map.get(k) {
                out.push_str(&format!("{}={}\n", k, v));
                written.insert(k.to_string());
            }
        }
        for (k, v) in &map {
            if !written.contains(k) {
                out.push_str(&format!("{}={}\n", k, v));
            }
        }
        if let Err(e) = fs::write(&path, out) {
            let err_msg = to_wstring(&format!("Không thể lưu cấu hình vào {}:\n{}", path.display(), e));
            let title = to_wstring("VnCharKey Settings");
            MessageBoxW(hwnd, err_msg.as_ptr(), title.as_ptr(), MB_OK | MB_ICONERROR);
            return;
        }
        notify_running_instance_reload();

        let msg = to_wstring("Đã lưu cấu hình. Ứng dụng VnCharKey đang chạy sẽ tự tải lại.");
        let title = to_wstring("VnCharKey Settings");
        MessageBoxW(hwnd, msg.as_ptr(), title.as_ptr(), MB_OK | MB_ICONINFORMATION);
    }

    unsafe extern "system" fn settings_wnd_proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
        match msg {
            WM_COMMAND => {
                let id = (wparam & 0xFFFF) as i32;
                match id {
                    SID_SAVE => { save_settings_from_ui(hwnd); }
                    SID_OPEN_CONFIG => {
                        if let Some(dir) = config_path().parent() {
                            let _ = Command::new("explorer.exe").arg(dir).spawn();
                        }
                    }
                    SID_OPEN_MACROS => { open_file_in_notepad(macros_path()); }
                    SID_OPEN_DICT => { open_file_in_notepad(dict_path()); }
                    _ => {}
                }
                0
            }
            WM_CLOSE => { DestroyWindow(hwnd); 0 }
            WM_DESTROY => { PostQuitMessage(0); 0 }
            _ => DefWindowProcW(hwnd, msg, wparam, lparam),
        }
    }

    pub unsafe fn run_settings() {
        ensure_config_files();
        let _ = fcitx5_vnchkey_settings::run_gui();
    }

    pub unsafe fn run_settings_win32_legacy() {
        ensure_config_files();
        let hinstance = GetModuleHandleW(null_mut());
        let class_name = to_wstring(SETTINGS_CLASS);

        let app_icon = {
            let ic = LoadIconW(hinstance, 1 as *const u16);
            if ic.is_null() { LoadIconW(null_mut(), IDI_APPLICATION) } else { ic }
        };
        let wc = WNDCLASSW {
            style: 0,
            lpfnWndProc: Some(settings_wnd_proc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: hinstance,
            hIcon: app_icon,
            hCursor: LoadCursorW(null_mut(), IDC_ARROW),
            hbrBackground: (COLOR_BTNFACE + 1) as HBRUSH,
            lpszMenuName: null_mut(),
            lpszClassName: class_name.as_ptr(),
        };
        RegisterClassW(&wc);

        let hwnd = CreateWindowExW(
            WS_EX_APPWINDOW,
            class_name.as_ptr(),
            to_wstring("vnchKey - Bảng Điều Khiển").as_ptr(),
            WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX | WS_VISIBLE,
            CW_USEDEFAULT, CW_USEDEFAULT, 560, 560,
            null_mut(), null_mut(), hinstance, null_mut(),
        );
        SendMessageW(hwnd, WM_SETICON, ICON_SMALL as WPARAM, app_icon as LPARAM);
        SendMessageW(hwnd, WM_SETICON, ICON_BIG as WPARAM, app_icon as LPARAM);

        let font = GetStockObject(DEFAULT_GUI_FONT);
        let map = read_config_map();
        let mut y = 16;
        let left = 20;
        let col2 = 290;

        let lbl_method = create_label(hwnd, hinstance, "Kiểu gõ:", left, y + 3, 80, 20);
        SendMessageW(lbl_method, WM_SETFONT, font as WPARAM, 1);
        let method = create_combo(hwnd, hinstance, SID_METHOD, 110, y, 140, 200);
        for s in ["Auto", "Telex", "VNI", "Simple Telex"] { combo_add(method, s); }
        let mval = cfg_str(&map, "method", "auto");
        combo_set(method, match mval { "telex" => 1, "vni" => 2, "simpletelex" | "simple_telex" => 3, _ => 0 });
        SendMessageW(method, WM_SETFONT, font as WPARAM, 1);

        let lbl_charset = create_label(hwnd, hinstance, "Bảng mã:", col2, y + 3, 90, 20);
        SendMessageW(lbl_charset, WM_SETFONT, font as WPARAM, 1);
        let charset = create_combo(hwnd, hinstance, SID_CHARSET, col2 + 95, y, 130, 200);
        for s in ["Unicode (NFC)", "Unicode Tổ hợp"] { combo_add(charset, s); }
        combo_set(charset, if matches!(cfg_str(&map, "charset", "unicode"), "composite" | "nfd") { 1 } else { 0 });
        SendMessageW(charset, WM_SETFONT, font as WPARAM, 1);
        y += 36;

        let lbl_tone = create_label(hwnd, hinstance, "Kiểu dấu:", left, y + 3, 80, 20);
        SendMessageW(lbl_tone, WM_SETFONT, font as WPARAM, 1);
        let tone = create_combo(hwnd, hinstance, SID_TONE, 110, y, 140, 200);
        for s in ["Cổ điển (òa, òe)", "Hiện đại (oà, oè)"] { combo_add(tone, s); }
        combo_set(tone, if cfg_str(&map, "tone_style", "classic") == "modern" { 1 } else { 0 });
        SendMessageW(tone, WM_SETFONT, font as WPARAM, 1);

        let lbl_habit_th = create_label(hwnd, hinstance, "Ngưỡng học:", col2, y + 3, 90, 20);
        SendMessageW(lbl_habit_th, WM_SETFONT, font as WPARAM, 1);
        let habit_th = create_combo(hwnd, hinstance, SID_HABIT_THRESHOLD, col2 + 95, y, 130, 200);
        for s in ["2", "3", "4", "5", "6", "8"] { combo_add(habit_th, s); }
        let hv = cfg_str(&map, "habit_threshold", "4");
        combo_set(habit_th, match hv { "2"=>0,"3"=>1,"5"=>2,"6"=>3,"8"=>4,_=>2 }); // rough, fix below
        SendMessageW(habit_th, WM_SETFONT, font as WPARAM, 1);
        y += 44;

        let mut checks: Vec<(i32, HWND)> = Vec::new();
        let mut add_check = |label: &str, id: i32, key: &str, default: bool, x: i32, yy: &mut i32| {
            let h = create_checkbox(hwnd, hinstance, label, id, x, *yy, 250, 24);
            set_check(h, cfg_bool(&map, key, default));
            SendMessageW(h, WM_SETFONT, font as WPARAM, 1);
            checks.push((id, h));
            *yy += 28;
        };

        let mut yl = y;
        let mut yr = y;
        add_check("Kiểm tra chánh tả", SID_SPELL, "spell_check", true, left, &mut yl);
        add_check("Tự khôi phục Tiếng Anh", SID_AUTORESTORE, "auto_restore", true, left, &mut yl);
        add_check("ESC khôi phục gốc", SID_ESCRESTORE, "esc_restore", false, left, &mut yl);
        add_check("Gõ tắt ngoặc []", SID_BRACKET, "bracket_transform", false, left, &mut yl);
        add_check("Quick Telex (cc=ch...)", SID_QUICK_TELEX, "quick_telex", false, left, &mut yl);
        add_check("Phụ âm đầu nhanh", SID_QUICK_START, "quick_start_consonant", false, left, &mut yl);
        add_check("Phụ âm cuối nhanh", SID_QUICK_END, "quick_end_consonant", false, left, &mut yl);
        add_check("Bật gõ tắt (macro)", SID_MACRO, "macro_enabled", true, left, &mut yl);
        add_check("Bật từ điển cá nhân", SID_DICT, "dict_enabled", true, left, &mut yl);
        add_check("Học thói quen gõ", SID_HABIT, "learn_habits", true, left, &mut yl);

        add_check("Nhớ theo ứng dụng", SID_PER_APP, "per_app", true, col2, &mut yr);
        add_check("Thêm space sau dấu câu", SID_AUTO_SPACE, "auto_space_after_punctuation", false, col2, &mut yr);
        add_check("Tự viết hoa đầu câu", SID_AUTO_CAP, "auto_capitalize", false, col2, &mut yr);
        add_check("Neo viết hoa/thường đầu từ", SID_CASE_ANCHOR, "initial_case_anchor", false, col2, &mut yr);
        add_check("Sentence momentum", SID_MOMENTUM, "sentence_momentum", false, col2, &mut yr);
        add_check("Phụ âm mở rộng (f, w, z, dz)", SID_FOREIGN_CONSONANTS, "allow_foreign_consonants", true, col2, &mut yr);
        add_check("Biến w đứng sau thành ư", SID_W_NON_START, "w_non_start", false, col2, &mut yr);
        add_check("Ngữ cảnh toán học", SID_MATH, "math_context", false, col2, &mut yr);
        add_check("Ưu tiên TV khi va chạm", SID_COLLISION_VN, "collision_prefers_vietnamese", false, col2, &mut yr);
        add_check("Phân giải va chạm theo tần suất", SID_FREQ_DISAMBIG, "frequency_disambiguation", false, col2, &mut yr);
        add_check("Backspace theo âm tiết", SID_BACKSPACE_SYL, "backspace_by_syllable", false, col2, &mut yr);
        add_check("Coi trước macro", SID_MACRO_PREVIEW, "macro_preview", false, col2, &mut yr);
        add_check("Developer mode", SID_DEV_MODE, "developer_mode", true, col2, &mut yr);

        y = yl.max(yr) + 16;
        let btn_save = create_button(hwnd, hinstance, "Lưu thay đổi", SID_SAVE, left, y, 105, 32);
        let btn_cfg = create_button(hwnd, hinstance, "Mở thư mục config", SID_OPEN_CONFIG, 135, y, 135, 32);
        let btn_macro = create_button(hwnd, hinstance, "Mở macro", SID_OPEN_MACROS, 280, y, 95, 32);
        let btn_dict = create_button(hwnd, hinstance, "Mở từ điển cá nhân", SID_OPEN_DICT, 385, y, 135, 32);
        for b in [btn_save, btn_cfg, btn_macro, btn_dict] { SendMessageW(b, WM_SETFONT, font as WPARAM, 1); }

        // Fix habit threshold selection (index mapping above was off)
        let ht_idx = match hv { "2"=>0,"3"=>1,"4"=>2,"5"=>3,"6"=>4,"8"=>5,_=>2 };
        combo_set(habit_th, ht_idx);

        SETTINGS_CTLS.with(|c| {
            *c.borrow_mut() = Some(SettingsControls { method, charset, tone, habit_threshold: habit_th, checks });
        });

        ShowWindow(hwnd, SW_SHOW);
        SetForegroundWindow(hwnd);

        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }

    fn open_settings_panel() {
        if let Ok(exe_path) = std::env::current_exe() {
            let _ = Command::new(exe_path).arg("--settings").spawn();
        }
    }

    const IDC_EDIT_SHORTCUT: i32 = 101;
    const IDC_EDIT_EXPANSION: i32 = 102;
    const IDC_ABOUT_BTN_WEB: i32 = 103;
    const IDC_ABOUT_BTN_CHECK: i32 = 104;

    fn add_or_update_macro(shortcut: &str, expansion: &str) -> std::io::Result<()> {
        super::add_or_update_macro_file(&macros_path(), shortcut, expansion)
    }

    unsafe extern "system" fn macro_dlg_wnd_proc(
        hwnd: HWND,
        msg: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        match msg {
            WM_CREATE => {
                let hinstance = GetModuleHandleW(null_mut());
                let hfont = GetStockObject(DEFAULT_GUI_FONT);

                let h_lbl1 = CreateWindowExW(
                    0,
                    to_wstring("STATIC").as_ptr(),
                    to_wstring("Từ viết tắt (ví dụ: vn, idk, sg):").as_ptr(),
                    WS_CHILD | WS_VISIBLE,
                    20,
                    16,
                    384,
                    18,
                    hwnd,
                    null_mut(),
                    hinstance,
                    null_mut(),
                );

                let h_edit1 = CreateWindowExW(
                    WS_EX_CLIENTEDGE,
                    to_wstring("EDIT").as_ptr(),
                    null_mut(),
                    WS_CHILD | WS_VISIBLE | WS_TABSTOP | WS_BORDER | (ES_AUTOHSCROLL as u32),
                    20,
                    36,
                    384,
                    26,
                    hwnd,
                    IDC_EDIT_SHORTCUT as isize as _,
                    hinstance,
                    null_mut(),
                );

                let h_lbl2 = CreateWindowExW(
                    0,
                    to_wstring("STATIC").as_ptr(),
                    to_wstring("Cụm từ thay thế (hỗ trợ $DATE, $TIME, $YEAR, $NOW):").as_ptr(),
                    WS_CHILD | WS_VISIBLE,
                    20,
                    72,
                    384,
                    18,
                    hwnd,
                    null_mut(),
                    hinstance,
                    null_mut(),
                );

                let h_edit2 = CreateWindowExW(
                    WS_EX_CLIENTEDGE,
                    to_wstring("EDIT").as_ptr(),
                    null_mut(),
                    WS_CHILD | WS_VISIBLE | WS_TABSTOP | WS_BORDER | (ES_AUTOHSCROLL as u32),
                    20,
                    92,
                    384,
                    26,
                    hwnd,
                    IDC_EDIT_EXPANSION as isize as _,
                    hinstance,
                    null_mut(),
                );

                let h_btn_ok = CreateWindowExW(
                    0,
                    to_wstring("BUTTON").as_ptr(),
                    to_wstring("Lưu").as_ptr(),
                    WS_CHILD | WS_VISIBLE | WS_TABSTOP | (BS_DEFPUSHBUTTON as u32),
                    214,
                    140,
                    90,
                    30,
                    hwnd,
                    IDOK as isize as _,
                    hinstance,
                    null_mut(),
                );

                let h_btn_cancel = CreateWindowExW(
                    0,
                    to_wstring("BUTTON").as_ptr(),
                    to_wstring("Hủy").as_ptr(),
                    WS_CHILD | WS_VISIBLE | WS_TABSTOP | (BS_PUSHBUTTON as u32),
                    314,
                    140,
                    90,
                    30,
                    hwnd,
                    IDCANCEL as isize as _,
                    hinstance,
                    null_mut(),
                );

                if !hfont.is_null() {
                    for child in [h_lbl1, h_edit1, h_lbl2, h_edit2, h_btn_ok, h_btn_cancel] {
                        if !child.is_null() {
                            SendMessageW(child, WM_SETFONT, hfont as WPARAM, 1);
                        }
                    }
                }

                SetFocus(h_edit1);
                0
            }
            WM_COMMAND => {
                let id = (wparam & 0xFFFF) as i32;
                if id == IDOK {
                    let mut buf_sc = [0u16; 128];
                    let len_sc = GetDlgItemTextW(
                        hwnd,
                        IDC_EDIT_SHORTCUT,
                        buf_sc.as_mut_ptr(),
                        buf_sc.len() as i32,
                    );
                    let shortcut =
                        String::from_utf16_lossy(&buf_sc[..len_sc as usize]).trim().to_string();

                    let mut buf_exp = [0u16; 512];
                    let len_exp = GetDlgItemTextW(
                        hwnd,
                        IDC_EDIT_EXPANSION,
                        buf_exp.as_mut_ptr(),
                        buf_exp.len() as i32,
                    );
                    let expansion =
                        String::from_utf16_lossy(&buf_exp[..len_exp as usize]).trim().to_string();

                    if shortcut.is_empty() || expansion.is_empty() {
                        MessageBoxW(
                            hwnd,
                            to_wstring("Vui lòng nhập đầy đủ Từ viết tắt và Cụm từ thay thế!").as_ptr(),
                            to_wstring("Thông báo — VnCharKey").as_ptr(),
                            MB_OK | MB_ICONWARNING,
                        );
                        return 0;
                    }

                    if let Err(e) = add_or_update_macro(&shortcut, &expansion) {
                        let err_msg = format!("Lỗi khi lưu gõ tắt: {}", e);
                        MessageBoxW(
                            hwnd,
                            to_wstring(&err_msg).as_ptr(),
                            to_wstring("Lỗi").as_ptr(),
                            MB_OK | MB_ICONERROR,
                        );
                        return 0;
                    }

                    STATE.with(|s| {
                        if let Ok(mut st) = s.try_borrow_mut() {
                            if let Some(p) = macros_path().to_str() {
                                st.engine.load_macros_from_file(p);
                            }
                        }
                    });

                    DestroyWindow(hwnd);
                    0
                } else if id == IDCANCEL {
                    DestroyWindow(hwnd);
                    0
                } else {
                    DefWindowProcW(hwnd, msg, wparam, lparam)
                }
            }
            WM_CLOSE => {
                DestroyWindow(hwnd);
                0
            }
            WM_APP_RELOAD_MACROS => {
                let cur_mtime = macros_path().metadata().and_then(|m| m.modified()).ok();
                STATE.with(|s| {
                    if let Ok(mut st) = s.try_borrow_mut() {
                        if cur_mtime.is_some() && cur_mtime != st.last_macros_mtime {
                            st.last_macros_mtime = cur_mtime;
                            if let Some(p) = macros_path().to_str() {
                                st.engine.load_macros_from_file(p);
                            }
                        }
                    }
                });
                0
            }
            WM_DESTROY => {
                STATE.with(|s| {
                    if let Ok(mut st) = s.try_borrow_mut() {
                        st.macro_dlg_hwnd = null_mut();
                    }
                });
                0
            }
            _ => DefWindowProcW(hwnd, msg, wparam, lparam),
        }
    }

    /// Hiển thị hộp thoại thêm Gõ Tắt mới (kiểu xKey)
    unsafe fn show_add_macro_dialog(parent_hwnd: HWND) {
        let existing = STATE.with(|s| s.try_borrow().map(|st| st.macro_dlg_hwnd).unwrap_or(null_mut()));
        if !existing.is_null() && IsWindow(existing) != 0 {
            SetForegroundWindow(existing);
            SetActiveWindow(existing);
            return;
        }

        let hinstance = GetModuleHandleW(null_mut());
        let class_name = to_wstring("VnCharKeyMacroDlgClass");

        let wc = WNDCLASSW {
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(macro_dlg_wnd_proc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: hinstance,
            hIcon: null_mut(),
            hCursor: LoadCursorW(null_mut(), IDC_ARROW),
            hbrBackground: (COLOR_BTNFACE + 1) as HBRUSH,
            lpszMenuName: null_mut(),
            lpszClassName: class_name.as_ptr(),
        };

        RegisterClassW(&wc);

        let screen_w = GetSystemMetrics(SM_CXSCREEN);
        let screen_h = GetSystemMetrics(SM_CYSCREEN);
        let width = 440;
        let height = 230;
        let x = (screen_w - width) / 2;
        let y = (screen_h - height) / 2;

        let hwnd_dlg = CreateWindowExW(
            WS_EX_DLGMODALFRAME | WS_EX_TOPMOST,
            class_name.as_ptr(),
            to_wstring("Thêm Gõ Tắt Mới — VnCharKey").as_ptr(),
            WS_POPUP | WS_CAPTION | WS_SYSMENU | WS_VISIBLE,
            x,
            y,
            width,
            height,
            parent_hwnd,
            null_mut(),
            hinstance,
            null_mut(),
        );

        if !hwnd_dlg.is_null() {
            STATE.with(|s| {
                if let Ok(mut st) = s.try_borrow_mut() {
                    st.macro_dlg_hwnd = hwnd_dlg;
                }
            });
            SetForegroundWindow(hwnd_dlg);
            SetActiveWindow(hwnd_dlg);
        }
    }

    const SS_ICON: u32 = 0x00000003;
    const STM_SETICON: u32 = 0x0170;

    unsafe extern "system" fn about_dlg_wnd_proc(
        hwnd: HWND,
        msg: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        match msg {
            WM_CREATE => {
                let hinstance = GetModuleHandleW(null_mut());
                let hfont = GetStockObject(DEFAULT_GUI_FONT);

                // Static icon control to display the high-res app logo (Resource ID 1)
                let h_icon = CreateWindowExW(
                    0,
                    to_wstring("STATIC").as_ptr(),
                    null_mut(),
                    WS_CHILD | WS_VISIBLE | SS_ICON,
                    20,
                    20,
                    48,
                    48,
                    hwnd,
                    null_mut(),
                    hinstance,
                    null_mut(),
                );

                let app_icon = LoadIconW(hinstance, 1 as *const u16);
                let valid_icon = if !app_icon.is_null() {
                    app_icon
                } else {
                    LoadIconW(null_mut(), IDI_APPLICATION)
                };

                if !h_icon.is_null() && !valid_icon.is_null() {
                    SendMessageW(h_icon, STM_SETICON, valid_icon as WPARAM, 0);
                }

                let cur_ver = env!("CARGO_PKG_VERSION");
                let header_text = format!("VnCharKey — Bộ Gõ Tiếng Việt (v{})", cur_ver);
                let h_header = CreateWindowExW(
                    0,
                    to_wstring("STATIC").as_ptr(),
                    to_wstring(&header_text).as_ptr(),
                    WS_CHILD | WS_VISIBLE,
                    80,
                    20,
                    380,
                    22,
                    hwnd,
                    null_mut(),
                    hinstance,
                    null_mut(),
                );

                let subheader_text = "Phát triển bởi Cộng đồng Tự do & No-Vici\nGiấy phép: GNU General Public License v3.0 (GPLv3)";
                let h_subheader = CreateWindowExW(
                    0,
                    to_wstring("STATIC").as_ptr(),
                    to_wstring(subheader_text).as_ptr(),
                    WS_CHILD | WS_VISIBLE,
                    80,
                    44,
                    380,
                    36,
                    hwnd,
                    null_mut(),
                    hinstance,
                    null_mut(),
                );

                let (words_typed, english_restored) = STATE.with(|s| {
                    s.try_borrow()
                        .map(|st| {
                            let st_stats = st.engine.stats();
                            (st_stats.words_typed, st_stats.english_restored)
                        })
                        .unwrap_or((0, 0))
                });
                let desc_text = format!(
                    "• 100% Thuần Việt, Hiện Đại, Nhẹ & Tốc Độ Cao\n\
                     • 100% Offline, bảo mật, không gởi dữ liệu ra ngoài\n\
                     • Tự động khôi phục Tiếng Anh, Smart Casing, hồi sinh từ\n\
                     • Tối ưu cho Excel, Word, Trình duyệt & Lập trình\n\
                     • Phiên làm việc: {} từ đã gõ | {} từ Tiếng Anh đã cứu",
                    words_typed, english_restored
                );
                let h_desc = CreateWindowExW(
                    0,
                    to_wstring("STATIC").as_ptr(),
                    to_wstring(&desc_text).as_ptr(),
                    WS_CHILD | WS_VISIBLE,
                    24,
                    90,
                    436,
                    95,
                    hwnd,
                    null_mut(),
                    hinstance,
                    null_mut(),
                );

                // Button: Trang Chủ / GitHub
                let h_btn_web = CreateWindowExW(
                    0,
                    to_wstring("BUTTON").as_ptr(),
                    to_wstring("Trang Chủ GitHub").as_ptr(),
                    WS_CHILD | WS_VISIBLE | WS_TABSTOP | (BS_PUSHBUTTON as u32),
                    24,
                    200,
                    140,
                    30,
                    hwnd,
                    IDC_ABOUT_BTN_WEB as isize as _,
                    hinstance,
                    null_mut(),
                );

                // Button: Kiểm tra cập nhật
                let h_btn_check = CreateWindowExW(
                    0,
                    to_wstring("BUTTON").as_ptr(),
                    to_wstring("Kiểm Tra Cập Nhật").as_ptr(),
                    WS_CHILD | WS_VISIBLE | WS_TABSTOP | (BS_PUSHBUTTON as u32),
                    174,
                    200,
                    150,
                    30,
                    hwnd,
                    IDC_ABOUT_BTN_CHECK as isize as _,
                    hinstance,
                    null_mut(),
                );

                // Button: Đóng
                let h_btn_close = CreateWindowExW(
                    0,
                    to_wstring("BUTTON").as_ptr(),
                    to_wstring("Đóng").as_ptr(),
                    WS_CHILD | WS_VISIBLE | WS_TABSTOP | (BS_DEFPUSHBUTTON as u32),
                    350,
                    200,
                    100,
                    30,
                    hwnd,
                    IDOK as isize as _,
                    hinstance,
                    null_mut(),
                );

                if !hfont.is_null() {
                    for child in [h_header, h_subheader, h_desc, h_btn_web, h_btn_check, h_btn_close] {
                        if !child.is_null() {
                            SendMessageW(child, WM_SETFONT, hfont as WPARAM, 1);
                        }
                    }
                }

                SetFocus(h_btn_close);
                0
            }
            WM_COMMAND => {
                let id = (wparam & 0xFFFF) as i32;
                if id == IDOK || id == IDCANCEL {
                    DestroyWindow(hwnd);
                    0
                } else if id == IDC_ABOUT_BTN_WEB {
                    let _ = Command::new("cmd")
                        .args(&["/c", "start", "https://github.com/no-vici/fcitx5-vnchkey"])
                        .spawn();
                    0
                } else if id == IDC_ABOUT_BTN_CHECK {
                    check_for_updates(hwnd, false);
                    0
                } else {
                    DefWindowProcW(hwnd, msg, wparam, lparam)
                }
            }
            WM_CLOSE => {
                DestroyWindow(hwnd);
                0
            }
            WM_APP_RELOAD_MACROS => {
                let cur_mtime = macros_path().metadata().and_then(|m| m.modified()).ok();
                STATE.with(|s| {
                    if let Ok(mut st) = s.try_borrow_mut() {
                        if cur_mtime.is_some() && cur_mtime != st.last_macros_mtime {
                            st.last_macros_mtime = cur_mtime;
                            if let Some(p) = macros_path().to_str() {
                                st.engine.load_macros_from_file(p);
                            }
                        }
                    }
                });
                0
            }
            WM_DESTROY => {
                STATE.with(|s| {
                    if let Ok(mut st) = s.try_borrow_mut() {
                        st.about_dlg_hwnd = null_mut();
                    }
                });
                0
            }
            _ => DefWindowProcW(hwnd, msg, wparam, lparam),
        }
    }

    /// Hiển thị hộp thoại About chuyên nghiệp với logo bộ gõ chính thức thay cho biểu tượng (i) hệ thống
    unsafe fn show_about_dialog(parent_hwnd: HWND) {
        let existing = STATE.with(|s| s.try_borrow().map(|st| st.about_dlg_hwnd).unwrap_or(null_mut()));
        if !existing.is_null() && IsWindow(existing) != 0 {
            SetForegroundWindow(existing);
            SetActiveWindow(existing);
            return;
        }

        let hinstance = GetModuleHandleW(null_mut());
        let class_name = to_wstring("VnCharKeyAboutDlgClass");

        let wc = WNDCLASSW {
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(about_dlg_wnd_proc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: hinstance,
            hIcon: LoadIconW(hinstance, 1 as *const u16),
            hCursor: LoadCursorW(null_mut(), IDC_ARROW),
            hbrBackground: (COLOR_BTNFACE + 1) as HBRUSH,
            lpszMenuName: null_mut(),
            lpszClassName: class_name.as_ptr(),
        };

        RegisterClassW(&wc);

        let screen_w = GetSystemMetrics(SM_CXSCREEN);
        let screen_h = GetSystemMetrics(SM_CYSCREEN);
        let width = 485;
        let height = 285;
        let x = (screen_w - width) / 2;
        let y = (screen_h - height) / 2;

        let cur_ver = env!("CARGO_PKG_VERSION");
        let title = format!("Giới thiệu VnCharKey v{}", cur_ver);

        let hwnd_dlg = CreateWindowExW(
            WS_EX_DLGMODALFRAME | WS_EX_TOPMOST,
            class_name.as_ptr(),
            to_wstring(&title).as_ptr(),
            WS_POPUP | WS_CAPTION | WS_SYSMENU | WS_VISIBLE,
            x,
            y,
            width,
            height,
            parent_hwnd,
            null_mut(),
            hinstance,
            null_mut(),
        );

        if !hwnd_dlg.is_null() {
            STATE.with(|s| {
                if let Ok(mut st) = s.try_borrow_mut() {
                    st.about_dlg_hwnd = hwnd_dlg;
                }
            });
            SetForegroundWindow(hwnd_dlg);
            SetActiveWindow(hwnd_dlg);
        }
    }

    /// Kiểm tra phiên bản mới từ GitHub Releases và tự động tải/cập nhật
    unsafe fn check_for_updates(hwnd: HWND, silent_if_latest: bool) {
        let hwnd_raw = hwnd as usize;
        std::thread::spawn(move || {
            let hwnd = hwnd_raw as HWND;
            let cur_ver = env!("CARGO_PKG_VERSION");
            // Sử dụng PowerShell để gọi GitHub Releases API và lấy tag mới nhất
            let ps_script = r#"[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12; $res = Invoke-RestMethod -Uri "https://api.github.com/repos/no-vici/fcitx5-vnchkey/releases/latest" -Headers @{"User-Agent"="vnchKey-AutoUpdater"}; Write-Output $res.tag_name"#;
            let output = Command::new("powershell")
                .args(&["-NoProfile", "-NonInteractive", "-Command", ps_script])
                .output();

            if let Ok(out) = output {
                let latest_tag = String::from_utf8_lossy(&out.stdout).trim().to_string();
                if latest_tag.is_empty() || latest_tag.to_lowercase().contains("error") {
                    if !silent_if_latest {
                        unsafe {
                            MessageBoxW(
                                hwnd,
                                to_wstring("Không thể kiểm tra bản cập nhật lúc này. Vui lòng kiểm tra lại kết nối mạng hoặc thử lại sau.").as_ptr(),
                                to_wstring("Kiểm tra cập nhật").as_ptr(),
                                MB_OK | MB_ICONWARNING,
                            );
                        }
                    }
                    return;
                }

                let clean_latest = latest_tag.trim_start_matches('v').trim();
                let clean_cur = cur_ver.trim_start_matches('v').trim();

                let parse_ver = |s: &str| -> (u32, u32, u32) {
                    let mut parts = s.split('.');
                    let maj = parts.next().and_then(|p| p.parse().ok()).unwrap_or(0);
                    let min = parts.next().and_then(|p| p.parse().ok()).unwrap_or(0);
                    let pat = parts.next().and_then(|p| p.parse().ok()).unwrap_or(0);
                    (maj, min, pat)
                };

                if parse_ver(clean_latest) > parse_ver(clean_cur) {
                    let msg = format!(
                        "Đã có phiên bản mới: {}\n(Phiên bản hiện tại của bạn: v{})\n\nBạn có muốn tự động tải và cập nhật VnCharKey ngay bây giờ không?",
                        latest_tag, cur_ver
                    );
                    let res = unsafe {
                        MessageBoxW(
                            hwnd,
                            to_wstring(&msg).as_ptr(),
                            to_wstring("Đã có bản cập nhật mới!").as_ptr(),
                            MB_YESNO | MB_ICONQUESTION,
                        )
                    };

                    if res == IDYES {
                        // Chạy script PowerShell tự động tải VnCharKey.exe mới, thay thế và khởi động lại
                        let update_ps = format!(
                            r#"$ErrorActionPreference = 'Stop';
[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12;
$curExe = [System.Diagnostics.Process]::GetCurrentProcess().MainModule.FileName;
$tmpExe = "$env:TEMP\VnCharKey_new.exe";
$url = "https://github.com/no-vici/fcitx5-vnchkey/releases/download/{}/VnCharKey.exe";
Invoke-WebRequest -Uri $url -OutFile $tmpExe -UserAgent "vnchKey-AutoUpdater";
Start-Sleep -Seconds 1;
$batch = "$env:TEMP\update_vncharkey.bat";
$cmd = ":repeat`r`ntaskkill /f /im VnCharKey.exe >nul 2>&1`r`ntimeout /t 1 /nobreak >nul`r`nmove /y `"$tmpExe`" `"$curExe`" >nul 2>&1`r`nif errorlevel 1 goto repeat`r`nstart `"`" `"$curExe`"`r`ndel `"%~f0`"";
Set-Content -Path $batch -Value $cmd -Encoding ASCII;
Start-Process -FilePath $batch -WindowStyle Hidden;
"#,
                            latest_tag
                        );

                        let _ = Command::new("powershell")
                            .args(&["-NoProfile", "-NonInteractive", "-Command", &update_ps])
                            .spawn();
                        std::process::exit(0);
                    }
                } else if !silent_if_latest {
                    let msg = format!(
                        "Bạn đang sử dụng phiên bản mới nhất: v{}!\nKhông có bản cập nhật nào mới hơn.",
                        cur_ver
                    );
                    unsafe {
                        MessageBoxW(
                            hwnd,
                            to_wstring(&msg).as_ptr(),
                            to_wstring("Kiểm tra cập nhật").as_ptr(),
                            MB_OK | MB_ICONINFORMATION,
                        );
                    }
                }
            } else if !silent_if_latest {
                unsafe {
                    MessageBoxW(
                        hwnd,
                        to_wstring("Không thể khởi chạy tiến trình kiểm tra cập nhật.").as_ptr(),
                        to_wstring("Lỗi").as_ptr(),
                        MB_OK | MB_ICONERROR,
                    );
                }
            }
        });
    }

    /// Sends Backspaces and UTF-16 characters via two-stage `SendInput` with micro-pause.
    /// In complex apps (Excel, Word, Chromium, Google Docs), sending Backspaces and Unicode
    /// characters in a single 0ms batch causes the app's DOM/caret calculations to process
    /// Backspace out of order, resulting in swallowed characters or mangled words (e.g. "T ờiơ").
    /// Splitting Backspaces into Stage 1, followed by a 1-2ms micro-pause, guarantees that
    /// the host application has fully cleared the old characters before Stage 2 injects the new glyphs.
    unsafe fn emit_forward_deletes(count: usize) {
        if count == 0 {
            return;
        }
        let mut inputs: Vec<INPUT> = Vec::with_capacity(count * 2);
        for _ in 0..count {
            inputs.push(INPUT {
                r#type: INPUT_KEYBOARD,
                Anonymous: INPUT_0 {
                    ki: KEYBDINPUT {
                        wVk: VK_DELETE,
                        wScan: 0x53,
                        dwFlags: KEYEVENTF_EXTENDEDKEY,
                        time: 0,
                        dwExtraInfo: VNCHARKEY_INJECTED_TAG,
                    },
                },
            });
            inputs.push(INPUT {
                r#type: INPUT_KEYBOARD,
                Anonymous: INPUT_0 {
                    ki: KEYBDINPUT {
                        wVk: VK_DELETE,
                        wScan: 0x53,
                        dwFlags: KEYEVENTF_EXTENDEDKEY | KEYEVENTF_KEYUP,
                        time: 0,
                        dwExtraInfo: VNCHARKEY_INJECTED_TAG,
                    },
                },
            });
        }
        SendInput(inputs.len() as u32, inputs.as_ptr(), std::mem::size_of::<INPUT>() as i32);
    }

    unsafe fn is_foreground_chromium() -> bool {
        let hwnd = windows_sys::Win32::UI::WindowsAndMessaging::GetForegroundWindow();
        if hwnd.is_null() {
            return false;
        }
        let mut buf = [0u16; 64];
        let len = windows_sys::Win32::UI::WindowsAndMessaging::GetClassNameW(
            hwnd,
            buf.as_mut_ptr(),
            buf.len() as i32,
        );
        if len <= 0 {
            return false;
        }
        let class_name = String::from_utf16_lossy(&buf[..len as usize]);
        class_name.starts_with("Chrome_WidgetWin_")
    }

    unsafe fn emit_output(backspaces: usize, commit_text: &str, allow_omnibox_cleanup: bool) {
        let (cleaned_text, move_left_count) = if let Some(pos) = commit_text.find("{cursor}") {
            let mut s = String::with_capacity(commit_text.len());
            s.push_str(&commit_text[..pos]);
            let after = &commit_text[pos + "{cursor}".len()..];
            s.push_str(after);
            (std::borrow::Cow::Owned(s), after.chars().count())
        } else if let Some(pos) = commit_text.find("$|") {
            let mut s = String::with_capacity(commit_text.len());
            s.push_str(&commit_text[..pos]);
            let after = &commit_text[pos + "$|".len()..];
            s.push_str(after);
            (std::borrow::Cow::Owned(s), after.chars().count())
        } else {
            (std::borrow::Cow::Borrowed(commit_text), 0)
        };
        let utf16: Vec<u16> = cleaned_text.encode_utf16().collect();
        if backspaces == 0 && utf16.is_empty() {
            return;
        }

        // Stage 1: Send Backspaces if any
        if backspaces > 0 {
            // Chrome/Edge/Brave Omnibox inline-autocomplete selects the suggested suffix
            // after the caret; the first Backspace only clears that selection instead of
            // deleting the typed character (causing "TRÀ" -> "traà"). Send a Forward Delete
            // first to dismiss any inline-autocomplete selection.
            if allow_omnibox_cleanup && is_foreground_chromium() {
                emit_forward_deletes(1);
                std::thread::yield_now();
            }
            let mut bs_inputs: Vec<INPUT> = Vec::with_capacity(backspaces * 2);
            for _ in 0..backspaces {
                bs_inputs.push(INPUT {
                    r#type: INPUT_KEYBOARD,
                    Anonymous: INPUT_0 {
                        ki: KEYBDINPUT {
                            wVk: VK_BACK,
                            wScan: 0x0E, // Standard hardware scan code for Backspace
                            dwFlags: 0,
                            time: 0,
                            dwExtraInfo: VNCHARKEY_INJECTED_TAG,
                        },
                    },
                });
                bs_inputs.push(INPUT {
                    r#type: INPUT_KEYBOARD,
                    Anonymous: INPUT_0 {
                        ki: KEYBDINPUT {
                            wVk: VK_BACK,
                            wScan: 0x0E,
                            dwFlags: KEYEVENTF_KEYUP,
                            time: 0,
                            dwExtraInfo: VNCHARKEY_INJECTED_TAG,
                        },
                    },
                });
            }

            SendInput(
                bs_inputs.len() as u32,
                bs_inputs.as_ptr(),
                size_of::<INPUT>() as i32,
            );

            // Micro-yield: allow Excel/Word/Browser message loop & caret repositioning to settle
            // without incurring Windows' 15.6ms default sleep(1) timer tick penalty.
            if !utf16.is_empty() {
                std::thread::yield_now();
            }
        }

        // Stage 2: Send Unicode characters
        if !utf16.is_empty() {
            let mut char_inputs: Vec<INPUT> = Vec::with_capacity(utf16.len() * 2);
            for code_unit in utf16 {
                char_inputs.push(INPUT {
                    r#type: INPUT_KEYBOARD,
                    Anonymous: INPUT_0 {
                        ki: KEYBDINPUT {
                            wVk: 0,
                            wScan: code_unit,
                            dwFlags: KEYEVENTF_UNICODE,
                            time: 0,
                            dwExtraInfo: VNCHARKEY_INJECTED_TAG,
                        },
                    },
                });
                char_inputs.push(INPUT {
                    r#type: INPUT_KEYBOARD,
                    Anonymous: INPUT_0 {
                        ki: KEYBDINPUT {
                            wVk: 0,
                            wScan: code_unit,
                            dwFlags: KEYEVENTF_UNICODE | KEYEVENTF_KEYUP,
                            time: 0,
                            dwExtraInfo: VNCHARKEY_INJECTED_TAG,
                        },
                    },
                });
            }

            SendInput(
                char_inputs.len() as u32,
                char_inputs.as_ptr(),
                size_of::<INPUT>() as i32,
            );
        }

        // Stage 3: Move caret left to {cursor} / $| marker if present
        if move_left_count > 0 {
            std::thread::yield_now();
            let mut left_inputs: Vec<INPUT> = Vec::with_capacity(move_left_count * 2);
            for _ in 0..move_left_count {
                left_inputs.push(INPUT {
                    r#type: INPUT_KEYBOARD,
                    Anonymous: INPUT_0 {
                        ki: KEYBDINPUT {
                            wVk: 0x25, // VK_LEFT
                            wScan: 0x4B,
                            dwFlags: KEYEVENTF_EXTENDEDKEY,
                            time: 0,
                            dwExtraInfo: VNCHARKEY_INJECTED_TAG,
                        },
                    },
                });
                left_inputs.push(INPUT {
                    r#type: INPUT_KEYBOARD,
                    Anonymous: INPUT_0 {
                        ki: KEYBDINPUT {
                            wVk: 0x25, // VK_LEFT
                            wScan: 0x4B,
                            dwFlags: KEYEVENTF_EXTENDEDKEY | KEYEVENTF_KEYUP,
                            time: 0,
                            dwExtraInfo: VNCHARKEY_INJECTED_TAG,
                        },
                    },
                });
            }
            SendInput(
                left_inputs.len() as u32,
                left_inputs.as_ptr(),
                size_of::<INPUT>() as i32,
            );
        }
    }

    /// Translates virtual key and current keyboard state to a Unicode `char`.
    unsafe fn vk_to_char(vk: u32, scan_code: u32) -> Option<char> {
        let mut key_state = [0u8; 256];
        if GetKeyboardState(key_state.as_mut_ptr()) == 0 {
            return None;
        }

        // Live hardware state synchronization for Shift and CapsLock:
        // When low-level hooks run, GetKeyboardState can contain stale modifier flags from previous strokes.
        // We explicitly sync VK_SHIFT, VK_LSHIFT, VK_RSHIFT and VK_CAPITAL with GetAsyncKeyState/GetKeyState.
        let shift_pressed = ((GetAsyncKeyState(VK_SHIFT as i32) as u16 & 0x8000) != 0)
            || ((GetAsyncKeyState(VK_LSHIFT as i32) as u16 & 0x8000) != 0)
            || ((GetAsyncKeyState(VK_RSHIFT as i32) as u16 & 0x8000) != 0);
        let shift_val = if shift_pressed { 0x80 } else { 0 };
        key_state[VK_SHIFT as usize] = shift_val;
        key_state[VK_LSHIFT as usize] = shift_val;
        key_state[VK_RSHIFT as usize] = shift_val;

        let caps_on = (GetKeyState(VK_CAPITAL as i32) & 0x0001) != 0;
        key_state[VK_CAPITAL as usize] = if caps_on { 0x01 } else { 0 };

        let mut buf = [0u16; 4];
        let len = ToUnicode(vk, scan_code, key_state.as_ptr(), buf.as_mut_ptr(), 4, 0);
        if len == 1 {
            char::from_u32(buf[0] as u32)
        } else {
            None
        }
    }

    pub unsafe extern "system" fn keyboard_hook_proc(
        code: i32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        if code < 0 {
            return CallNextHookEx(null_mut(), code, wparam, lparam);
        }

        let kbd = &*(lparam as *const KBDLLHOOKSTRUCT);

        // Ignore synthetic events injected by VnCharKey itself
        if kbd.dwExtraInfo == VNCHARKEY_INJECTED_TAG {
            return CallNextHookEx(null_mut(), code, wparam, lparam);
        }

        let msg = wparam as u32;
        let is_keydown = msg == WM_KEYDOWN || msg == WM_SYSKEYDOWN;
        let is_keyup = msg == WM_KEYUP || msg == WM_SYSKEYUP;
        let vk = kbd.vkCode as u16;

        let is_ctrl = vk == VK_LCONTROL || vk == VK_RCONTROL || vk == VK_CONTROL;
        let is_shift = vk == VK_LSHIFT || vk == VK_RSHIFT || vk == VK_SHIFT;
        let is_alt = vk == VK_LMENU || vk == VK_RMENU || vk == VK_MENU;
        let is_win = vk == VK_LWIN || vk == VK_RWIN;
        let is_mod = is_ctrl || is_shift || is_alt || is_win;

        // Read live modifier state directly from Win32 (plus current key event) to prevent state desync
        let ctrl_down = ((GetAsyncKeyState(VK_CONTROL as i32) as u16 & 0x8000) != 0 || (is_keydown && is_ctrl)) && !(is_keyup && is_ctrl);
        let shift_down = ((GetAsyncKeyState(VK_SHIFT as i32) as u16 & 0x8000) != 0 || (is_keydown && is_shift)) && !(is_keyup && is_shift);
        let alt_down = ((GetAsyncKeyState(VK_MENU as i32) as u16 & 0x8000) != 0 || (is_keydown && is_alt)) && !(is_keyup && is_alt);
        let win_down = ((GetAsyncKeyState(VK_LWIN as i32) as u16 & 0x8000) != 0
            || (GetAsyncKeyState(VK_RWIN as i32) as u16 & 0x8000) != 0
            || (is_keydown && is_win))
            && !(is_keyup && is_win);

        // --- Custom Shortcut Recorder Mode ---
        let mut recorded_new_shortcut = false;
        STATE.with(|s| {
            let Ok(mut st) = s.try_borrow_mut() else { return; };
            if st.recording_mode != RecordingMode::None {
                if is_keydown {
                    if !is_mod {
                        // User pressed a regular key while holding modifiers!
                        if vk == VK_ESCAPE {
                            st.recording_mode = RecordingMode::None;
                            recorded_new_shortcut = true;
                        } else {
                            let new_sc = CustomShortcut::from_modifiers_and_key(
                                ctrl_down,
                                shift_down,
                                alt_down,
                                win_down,
                                vk,
                            );
                            if st.recording_mode == RecordingMode::ToggleShortcut {
                                st.shortcut = new_sc;
                            } else if st.recording_mode == RecordingMode::FlipShortcut {
                                st.flip_shortcut = new_sc;
                            }
                            save_shortcut_config(&st.shortcut, &st.flip_shortcut);
                            st.recording_mode = RecordingMode::None;
                            recorded_new_shortcut = true;
                        }
                    }
                } else if is_keyup && st.recording_mode == RecordingMode::ToggleShortcut {
                    // Modifier-only chord recording for Toggle Shortcut (when user releases one of the modifiers)
                    if is_mod && !st.other_key_during_chord {
                        let had_ctrl = ctrl_down || is_ctrl;
                        let had_shift = shift_down || is_shift;
                        let had_alt = alt_down || is_alt;
                        let had_win = win_down || is_win;
                        let mod_count = (had_ctrl as u8) + (had_shift as u8) + (had_alt as u8) + (had_win as u8);
                        if mod_count >= 1 {
                            st.shortcut = CustomShortcut::from_modifiers_and_key(
                                had_ctrl,
                                had_shift,
                                had_alt,
                                had_win,
                                0,
                            );
                            save_shortcut_config(&st.shortcut, &st.flip_shortcut);
                            st.recording_mode = RecordingMode::None;
                            recorded_new_shortcut = true;
                        }
                    }
                }
            }
        });

        if recorded_new_shortcut {
            STATE.with(|s| {
                if let Ok(st) = s.try_borrow() {
                    update_tray_tooltip(st.hwnd, st.enabled, st.method);
                }
            });
            return 1;
        }

        // --- Active Toggle Shortcut Trigger Evaluation ---
        let mut shortcut_triggered = false;
        STATE.with(|s| {
            let Ok(mut st) = s.try_borrow_mut() else { return; };
            if is_keydown {
                if !is_mod && (ctrl_down || shift_down || alt_down || win_down) {
                    st.other_key_during_chord = true;
                    st.chord_armed = false;
                }

                if !st.shortcut.is_disabled() {
                    if st.shortcut.key_code != 0 {
                        if st.shortcut.key_code == vk
                            && st.shortcut.ctrl == ctrl_down
                            && st.shortcut.shift == shift_down
                            && st.shortcut.alt == alt_down
                            && st.shortcut.win == win_down
                        {
                            shortcut_triggered = true;
                        }
                    } else if is_mod && !st.other_key_during_chord {
                        // Arm modifier-only chord when exact required modifiers are down
                        if st.shortcut.ctrl == ctrl_down
                            && st.shortcut.shift == shift_down
                            && st.shortcut.alt == alt_down
                            && st.shortcut.win == win_down
                        {
                            st.chord_armed = true;
                        } else {
                            // Extra undesired modifier pressed
                            let extra_mod = (ctrl_down && !st.shortcut.ctrl)
                                || (shift_down && !st.shortcut.shift)
                                || (alt_down && !st.shortcut.alt)
                                || (win_down && !st.shortcut.win);
                            if extra_mod {
                                st.chord_armed = false;
                            }
                        }
                    }
                }
            } else if is_keyup {
                if !st.shortcut.is_disabled() && st.shortcut.key_code == 0 {
                    if is_mod && st.chord_armed && !st.other_key_during_chord {
                        shortcut_triggered = true;
                        st.chord_armed = false;
                    }
                }
                if !ctrl_down && !shift_down && !alt_down && !win_down {
                    st.other_key_during_chord = false;
                    st.chord_armed = false;
                }
            }
        });

        if shortcut_triggered {
            STATE.with(|s| {
                if let Ok(mut st) = s.try_borrow_mut() {
                    st.enabled = !st.enabled;
                    if st.per_app && !st.current_app.is_empty() {
                        let cur_app = st.current_app.clone();
                        let enabled = st.enabled;
                        st.app_states.insert(cur_app, enabled);
                    }
                    st.engine.reset();
                        st.caret_back = 0;
                    update_tray_tooltip(st.hwnd, st.enabled, st.method);
                }
            });
            return 1;
        }

        if is_mod || !is_keydown {
            return CallNextHookEx(null_mut(), code, wparam, lparam);
        }

        // --- Flip Word Shortcut (Default: Ctrl + Shift + Z, customizable) ---
        // Only intercept if engine currently has an active word in buffer (`has_active_word()`),
        // so normal Redo (`Ctrl+Shift+Z`) in editors works 100% undisturbed when not mid-word!
        let flipped = STATE.with(|s| {
            let Ok(mut st) = s.try_borrow_mut() else { return false; };
            if st.enabled
                && !st.flip_shortcut.is_disabled()
                && st.flip_shortcut.key_code != 0
                && st.flip_shortcut.key_code == vk
                && st.flip_shortcut.ctrl == ctrl_down
                && st.flip_shortcut.shift == shift_down
                && st.flip_shortcut.alt == alt_down
                && st.flip_shortcut.win == win_down
                && st.engine.has_active_word()
            {
                if let Some(out) = st.engine.flip_current_word() {
                    emit_output(out.backspaces, &out.commit_text, false);
                    return true;
                }
            }
            false
        });
        if flipped {
            return 1;
        }

        // --- Case Converter Shortcut (Default: Ctrl + Shift + U) ---
        // Cycles word casing (lower -> UPPER -> Title Case) when active word exists!
        let case_cycled = STATE.with(|s| {
            let Ok(mut st) = s.try_borrow_mut() else { return false; };
            let sc_lower = st.case_converter_shortcut.to_ascii_lowercase();
            let case_triggered = match sc_lower.as_str() {
                "ctrl+shift+c" => ctrl_down && shift_down && !alt_down && !win_down && vk == 'C' as u16,
                "alt+c" => !ctrl_down && !shift_down && alt_down && !win_down && vk == 'C' as u16,
                "ctrl+alt+u" => ctrl_down && !shift_down && alt_down && !win_down && vk == 'U' as u16,
                "disabled" => false,
                _ => ctrl_down && shift_down && !alt_down && !win_down && vk == 'U' as u16,
            };
            if st.enabled && case_triggered && st.engine.has_active_word() {
                if let Some(out) = st.engine.cycle_current_word_case() {
                    emit_output(out.backspaces, &out.commit_text, false);
                    return true;
                }
            }
            false
        });
        if case_cycled {
            return 1;
        }

        if ctrl_down || alt_down || win_down {
            STATE.with(|s| {
                if let Ok(mut st) = s.try_borrow_mut() {
                    st.engine.reset();
                        st.caret_back = 0;
                }
            });
            return CallNextHookEx(null_mut(), code, wparam, lparam);
        }

        let consumed = STATE.with(|s| {
            let Ok(mut st) = s.try_borrow_mut() else { return false; };
            if !st.enabled {
                return false;
            }

            // Escape: Dokey-style revert
            if vk == VK_ESCAPE {
                if st.esc_restore {
                    if let Some(output) = st.engine.undo_to_raw() {
                        emit_output(output.backspaces, &output.commit_text, false);
                        return true;
                    }
                }
                st.engine.reset();
                        st.caret_back = 0;
                return false;
            }

            // Backspace: Macro undo check
            if vk == VK_BACK {
                if st.macro_enabled {
                    if let Some((bs, commit)) = st.engine.undo_macro_expansion() {
                        emit_output(bs, &commit, false);
                        return true;
                    }
                }
                st.engine.handle_backspace();
                return false;
            }

            // Navigation keys
            if vk == VK_LEFT || vk == VK_RIGHT {
                if st.engine.current_word().is_empty() && !shift_down && !ctrl_down && !alt_down {
                    if vk == VK_LEFT {
                        st.caret_back = st.caret_back.saturating_add(1);
                    } else {
                        st.caret_back = st.caret_back.saturating_sub(1);
                    }
                } else {
                    st.engine.reset();
                        st.caret_back = 0;
                    st.caret_back = 0;
                }
                return false;
            }
            if matches!(
                vk,
                VK_UP | VK_DOWN | VK_HOME | VK_END | VK_PRIOR | VK_NEXT | VK_TAB | VK_RETURN
            ) {
                st.engine.reset();
                        st.caret_back = 0;
                st.caret_back = 0;
                return false;
            }

            if let Some(ch) = vk_to_char(kbd.vkCode, kbd.scanCode) {
                if st.caret_back > 0 {
                    let cb = st.caret_back;
                    if let Some(edit) = st.engine.edit_at_caret_diff(cb, ch) {
                        st.caret_back = edit.new_caret_back;
                        if edit.forward_deletes > 0 {
                            emit_forward_deletes(edit.forward_deletes);
                        }
                        if edit.backspaces > 0 || !edit.commit_text.is_empty() {
                            emit_output(edit.backspaces, &edit.commit_text, false);
                        }
                        return true;
                    }
                    st.caret_back = 0;
                    st.engine.reset();
                        st.caret_back = 0;
                }
                if !ch.is_alphanumeric() && st.engine.macro_enabled() {
                    st.engine.set_clipboard_text(read_win32_clipboard_text());
                }
                let output = st.engine.process_key(ch, now_ms());
                if st.tracing_enabled {
                    let entry = format!("[key={:?}] {}", ch, st.engine.inspect_state());
                    if st.trace_log.len() >= 200 {
                        st.trace_log.pop_front();
                    }
                    st.trace_log.push_back(entry);
                }
                if output.consumed {
                    // Pass through unchanged single ASCII characters directly via CallNextHookEx
                    // instead of swallowing and re-injecting via KEYEVENTF_UNICODE (VK_PACKET).
                    // Excel in Ready Mode ignores VK_PACKET and only enters Cell Edit Mode on real WM_KEYDOWN.
                    if output.backspaces == 0
                        && output.commit_text.len() == 1
                        && ch.is_ascii()
                        && output.commit_text.as_bytes()[0] == ch as u8
                    {
                        return false;
                    }
                    emit_output(output.backspaces, &output.commit_text, true);
                    return true;
                }
            }
            false
        });

        if consumed {
            1
        } else {
            CallNextHookEx(null_mut(), code, wparam, lparam)
        }
    }

    pub unsafe extern "system" fn mouse_hook_proc(
        code: i32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        if code >= 0 {
            let msg = wparam as u32;
            if msg == WM_LBUTTONDOWN || msg == WM_RBUTTONDOWN || msg == WM_MBUTTONDOWN {
                STATE.with(|s| {
                    if let Ok(mut st) = s.try_borrow_mut() {
                        st.engine.reset();
                        st.caret_back = 0;
                    }
                });
            }
        }
        CallNextHookEx(null_mut(), code, wparam, lparam)
    }

    unsafe fn get_tray_icon(enabled: bool) -> windows_sys::Win32::UI::WindowsAndMessaging::HICON {
        let hinstance = GetModuleHandleW(null_mut());
        // Resource ID 2: 'V' badge icon, Resource ID 3: 'E' badge icon, Resource ID 1: default icon
        let icon_id = if enabled { 2 } else { 3 };
        let icon = LoadIconW(hinstance, icon_id as *const u16);
        if !icon.is_null() {
            icon
        } else {
            let fallback_icon = LoadIconW(hinstance, 1 as *const u16);
            if !fallback_icon.is_null() {
                fallback_icon
            } else {
                LoadIconW(null_mut(), IDI_APPLICATION)
            }
        }
    }

    static WM_TASKBARCREATED: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    const TRAY_RETRY_TIMER_ID: usize = 9001;

    unsafe fn add_tray_icon(hwnd: HWND) -> bool {
        let mut nid: NOTIFYICONDATAW = std::mem::zeroed();
        nid.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
        nid.hWnd = hwnd;
        nid.uID = 1;
        nid.uFlags = NIF_ICON | NIF_MESSAGE | NIF_TIP;
        nid.uCallbackMessage = WM_TRAYICON;
        nid.hIcon = get_tray_icon(true);

        let tip = to_wstring("VnCharKey [V] - Gõ Tiếng Việt (Tự do)\nNhấp trái để Bật/Tắt • Chuột phải để Mở Menu");
        for (i, &ch) in tip.iter().take(127).enumerate() {
            nid.szTip[i] = ch;
        }

        Shell_NotifyIconW(NIM_ADD, &nid) != 0
    }

    unsafe fn update_tray_tooltip(hwnd: HWND, enabled: bool, method: InputMethod) {
        let mut nid: NOTIFYICONDATAW = std::mem::zeroed();
        nid.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
        nid.hWnd = hwnd;
        nid.uID = 1;
        nid.uFlags = NIF_TIP | NIF_ICON;
        nid.hIcon = get_tray_icon(enabled);

        let m_str = match method {
            InputMethod::Auto => "Tự động (Auto)",
            InputMethod::Telex => "Telex",
            InputMethod::Vni => "VNI",
            InputMethod::SimpleTelex => "Simple Telex",
        };
        let status = if enabled {
            format!("VnCharKey [V] - Đang Bật ({})\nBấm để Tắt", m_str)
        } else {
            "VnCharKey [E] - Tạm Tắt (Tiếng Anh)\nBấm để Bật".to_string()
        };

        let tip = to_wstring(&status);
        for (i, &ch) in tip.iter().take(127).enumerate() {
            nid.szTip[i] = ch;
        }
        Shell_NotifyIconW(NIM_MODIFY, &nid);
    }

    unsafe fn remove_tray_icon(hwnd: HWND) {
        let mut nid: NOTIFYICONDATAW = std::mem::zeroed();
        nid.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
        nid.hWnd = hwnd;
        nid.uID = 1;
        Shell_NotifyIconW(NIM_DELETE, &nid);
    }

    unsafe fn show_context_menu(hwnd: HWND) {
        let menu = CreatePopupMenu();
        let Some((
            enabled,
            method,
            charset,
            tone,
            spell,
            restore,
            esc,
            bracket,
            macro_en,
            dict_en,
            per_app,
            habit_en,
            habit_threshold,
            case_anchor,
            shortcut,
            flip_shortcut,
        )) = STATE.with(|s| {
            s.try_borrow().ok().map(|st| (
                st.enabled,
                st.method,
                st.charset,
                st.tone_style,
                st.spell_check,
                st.auto_restore,
                st.esc_restore,
                st.bracket_transform,
                st.macro_enabled,
                st.dict_enabled,
                st.per_app,
                st.engine.habit_learning_enabled(),
                st.engine.habit_promote_threshold(),
                st.engine.initial_case_anchor(),
                st.shortcut.clone(),
                st.flip_shortcut.clone(),
            ))
        }) else {
            DestroyMenu(menu);
            return;
        };

        // 1. Trạng thái chính
        let toggle_label = to_wstring("Bật gõ Tiếng Việt");
        AppendMenuW(
            menu,
            MF_STRING | if enabled { MF_CHECKED } else { MF_UNCHECKED },
            ID_TRAY_TOGGLE,
            toggle_label.as_ptr(),
        );

        let per_app_label = to_wstring("Nhớ theo từng ứng dụng (Per-App)");
        AppendMenuW(
            menu,
            MF_STRING | if per_app { MF_CHECKED } else { MF_UNCHECKED },
            ID_TOGGLE_PER_APP,
            per_app_label.as_ptr(),
        );
        let (cur_app_name, is_excluded, excluded_list) = STATE.with(|s| {
            if let Ok(st) = s.try_borrow() {
                let cur = st.current_app.clone();
                let ex = !cur.is_empty() && st.excluded_apps.iter().any(|a| a.eq_ignore_ascii_case(&cur));
                (cur, ex, st.excluded_apps.clone())
            } else {
                (String::new(), false, Vec::new())
            }
        });
        let exclude_sub = CreatePopupMenu();
        if !cur_app_name.is_empty() {
            let ex_label = to_wstring(&format!("Loại trừ: {}", cur_app_name));
            AppendMenuW(
                exclude_sub,
                MF_STRING | if is_excluded { MF_CHECKED } else { MF_UNCHECKED },
                ID_TOGGLE_EXCLUDE_APP,
                ex_label.as_ptr(),
            );
            AppendMenuW(exclude_sub, MF_SEPARATOR, 0, null_mut());
        }
        if excluded_list.is_empty() {
            AppendMenuW(exclude_sub, MF_STRING | MF_GRAYED, 0, to_wstring("(Chưa có ứng dụng nào)").as_ptr());
        } else {
            for (idx, app) in excluded_list.iter().enumerate().take(100) {
                AppendMenuW(
                    exclude_sub,
                    MF_STRING | MF_CHECKED,
                    1200 + idx,
                    to_wstring(app).as_ptr(),
                );
            }
        }
        AppendMenuW(
            menu,
            MF_POPUP,
            exclude_sub as usize,
            to_wstring("Ứng dụng bị loại trừ").as_ptr(),
        );
        AppendMenuW(menu, MF_SEPARATOR, 0, null_mut());

        // 2. Kiểu gõ & Bảng mã
        let method_sub = CreatePopupMenu();
        AppendMenuW(
            method_sub,
            MF_STRING | if method == InputMethod::Auto { MF_CHECKED } else { 0 },
            ID_METHOD_AUTO,
            to_wstring("Tự động (Telex + VNI)").as_ptr(),
        );
        AppendMenuW(
            method_sub,
            MF_STRING | if method == InputMethod::Telex { MF_CHECKED } else { 0 },
            ID_METHOD_TELEX,
            to_wstring("Telex").as_ptr(),
        );
        AppendMenuW(
            method_sub,
            MF_STRING | if method == InputMethod::Vni { MF_CHECKED } else { 0 },
            ID_METHOD_VNI,
            to_wstring("VNI").as_ptr(),
        );
        AppendMenuW(
            method_sub,
            MF_STRING | if method == InputMethod::SimpleTelex { MF_CHECKED } else { 0 },
            ID_METHOD_SIMPLETELEX,
            to_wstring("Simple Telex").as_ptr(),
        );
        AppendMenuW(
            menu,
            MF_POPUP,
            method_sub as usize,
            to_wstring("Kiểu gõ").as_ptr(),
        );

        let style_sub = CreatePopupMenu();
        AppendMenuW(
            style_sub,
            MF_STRING | if tone == ToneStyle::Modern { MF_CHECKED } else { 0 },
            ID_TONE_MODERN,
            to_wstring("Dấu kiểu mới (oà, uý)").as_ptr(),
        );
        AppendMenuW(
            style_sub,
            MF_STRING | if tone == ToneStyle::Classic { MF_CHECKED } else { 0 },
            ID_TONE_CLASSIC,
            to_wstring("Dấu kiểu cũ (hòa, ủy)").as_ptr(),
        );
        AppendMenuW(style_sub, MF_SEPARATOR, 0, null_mut());
        AppendMenuW(
            style_sub,
            MF_STRING | if charset == Charset::Unicode { MF_CHECKED } else { 0 },
            ID_CHARSET_NFC,
            to_wstring("Unicode Dựng Sẵn (NFC)").as_ptr(),
        );
        AppendMenuW(
            style_sub,
            MF_STRING | if charset == Charset::UnicodeComposite { MF_CHECKED } else { 0 },
            ID_CHARSET_NFD,
            to_wstring("Unicode Tổ Hợp (NFD)").as_ptr(),
        );
        AppendMenuW(
            menu,
            MF_POPUP,
            style_sub as usize,
            to_wstring("Bảng mã & Dấu thanh").as_ptr(),
        );

        // 3. Phím tắt (gộp 2 submenu)
        let shortcut_parent = CreatePopupMenu();

        let sc_sub = CreatePopupMenu();
        let cur_sc_label = format!("Hiện tại: [{}]", shortcut.display_name);
        AppendMenuW(sc_sub, MF_STRING | MF_GRAYED, 0, to_wstring(&cur_sc_label).as_ptr());
        AppendMenuW(sc_sub, MF_SEPARATOR, 0, null_mut());
        AppendMenuW(sc_sub, MF_STRING, ID_SHORTCUT_RECORD, to_wstring("⌨️ Bấm để đặt phím tắt mới (Tự do)...").as_ptr());
        AppendMenuW(sc_sub, MF_SEPARATOR, 0, null_mut());
        let is_ctrl_shift = shortcut.ctrl && shortcut.shift && !shortcut.alt && !shortcut.win && shortcut.key_code == 0;
        let is_alt_z = !shortcut.ctrl && !shortcut.shift && shortcut.alt && !shortcut.win && shortcut.key_code == 'Z' as u16;
        let is_ctrl_space = shortcut.ctrl && !shortcut.shift && !shortcut.alt && !shortcut.win && shortcut.key_code == VK_SPACE;
        let is_win_space = !shortcut.ctrl && !shortcut.shift && !shortcut.alt && shortcut.win && shortcut.key_code == VK_SPACE;
        AppendMenuW(sc_sub, MF_STRING | if is_ctrl_shift { MF_CHECKED } else { 0 }, ID_SHORTCUT_CTRL_SHIFT, to_wstring("Ctrl + Shift (Nhấn rồi thả)").as_ptr());
        AppendMenuW(sc_sub, MF_STRING | if is_alt_z { MF_CHECKED } else { 0 }, ID_SHORTCUT_ALT_Z, to_wstring("Alt + Z").as_ptr());
        AppendMenuW(sc_sub, MF_STRING | if is_ctrl_space { MF_CHECKED } else { 0 }, ID_SHORTCUT_CTRL_SPACE, to_wstring("Ctrl + Space").as_ptr());
        AppendMenuW(sc_sub, MF_STRING | if is_win_space { MF_CHECKED } else { 0 }, ID_SHORTCUT_WIN_SPACE, to_wstring("Win + Space").as_ptr());
        AppendMenuW(sc_sub, MF_STRING | if shortcut.is_disabled() { MF_CHECKED } else { 0 }, ID_SHORTCUT_DISABLED, to_wstring("Tắt phím tắt chuyển nhanh").as_ptr());
        AppendMenuW(shortcut_parent, MF_POPUP, sc_sub as usize, to_wstring("Chuyển Việt / Anh").as_ptr());

        let flip_sub = CreatePopupMenu();
        let cur_flip_label = format!("Hiện tại: [{}]", flip_shortcut.display_name);
        AppendMenuW(flip_sub, MF_STRING | MF_GRAYED, 0, to_wstring(&cur_flip_label).as_ptr());
        AppendMenuW(flip_sub, MF_SEPARATOR, 0, null_mut());
        AppendMenuW(flip_sub, MF_STRING, ID_FLIP_RECORD, to_wstring("⌨️ Bấm để đặt phím tắt Đảo Từ mới...").as_ptr());
        AppendMenuW(flip_sub, MF_SEPARATOR, 0, null_mut());
        let is_flip_csz = flip_shortcut.ctrl && flip_shortcut.shift && !flip_shortcut.alt && !flip_shortcut.win && flip_shortcut.key_code == 'Z' as u16;
        let is_flip_alt_x = !flip_shortcut.ctrl && !flip_shortcut.shift && flip_shortcut.alt && !flip_shortcut.win && flip_shortcut.key_code == 'X' as u16;
        let is_flip_caz = flip_shortcut.ctrl && !flip_shortcut.shift && flip_shortcut.alt && !flip_shortcut.win && flip_shortcut.key_code == 'Z' as u16;
        AppendMenuW(flip_sub, MF_STRING | if is_flip_csz { MF_CHECKED } else { 0 }, ID_FLIP_CTRL_SHIFT_Z, to_wstring("Ctrl + Shift + Z (Chỉ khi đang gõ từ)").as_ptr());
        AppendMenuW(flip_sub, MF_STRING | if is_flip_alt_x { MF_CHECKED } else { 0 }, ID_FLIP_ALT_X, to_wstring("Alt + X").as_ptr());
        AppendMenuW(flip_sub, MF_STRING | if is_flip_caz { MF_CHECKED } else { 0 }, ID_FLIP_CTRL_ALT_Z, to_wstring("Ctrl + Alt + Z").as_ptr());
        AppendMenuW(flip_sub, MF_STRING | if flip_shortcut.is_disabled() { MF_CHECKED } else { 0 }, ID_FLIP_DISABLED, to_wstring("Tắt phím tắt Đảo Từ").as_ptr());
        AppendMenuW(shortcut_parent, MF_POPUP, flip_sub as usize, to_wstring("Đảo từ (Flip Word)").as_ptr());

        AppendMenuW(menu, MF_POPUP, shortcut_parent as usize, to_wstring("Phím tắt").as_ptr());
        AppendMenuW(menu, MF_SEPARATOR, 0, null_mut());

        // 4. Tính năng gõ thường dùng
        let (quick_telex, quick_start, quick_end, dev_mode, sentence_momentum, math_context, collision_prefers_vietnamese, frequency_disambiguation) = STATE.with(|s| {
            s.try_borrow()
                .ok()
                .map(|st| {
                    (
                        st.engine.quick_telex(),
                        st.engine.quick_start_consonant(),
                        st.engine.quick_end_consonant(),
                        st.engine.developer_mode(),
                        st.engine.sentence_momentum(),
                        st.engine.math_context(),
                        st.engine.collision_prefers_vietnamese(),
                        st.engine.frequency_disambiguation(),
                    )
                })
                .unwrap_or((false, false, false, true, false, false, false, false))
        });

        AppendMenuW(menu, MF_STRING | if spell { MF_CHECKED } else { 0 }, ID_TOGGLE_SPELLCHECK, to_wstring("Kiểm tra Chánh Tả").as_ptr());
        AppendMenuW(menu, MF_STRING | if restore { MF_CHECKED } else { 0 }, ID_TOGGLE_AUTORESTORE, to_wstring("Tự động khôi phục Tiếng Anh").as_ptr());

        let advanced_sub = CreatePopupMenu();
        AppendMenuW(advanced_sub, MF_STRING | if esc { MF_CHECKED } else { 0 }, ID_TOGGLE_ESCRESTORE, to_wstring("Hoàn nguyên từ bằng Esc").as_ptr());
        AppendMenuW(advanced_sub, MF_SEPARATOR, 0, null_mut());
        AppendMenuW(advanced_sub, MF_STRING | if case_anchor { MF_CHECKED } else { 0 }, ID_TOGGLE_CASE_ANCHOR, to_wstring("Đồng nhất chữ hoa theo chữ cái đầu (Được, được)").as_ptr());
        AppendMenuW(advanced_sub, MF_STRING | if dev_mode { MF_CHECKED } else { 0 }, ID_TOGGLE_DEV_MODE, to_wstring("Chế độ Code (Tự ngắt dấu trong `code`)").as_ptr());
        AppendMenuW(advanced_sub, MF_STRING | if sentence_momentum { MF_CHECKED } else { 0 }, ID_TOGGLE_SENTENCE_MOMENTUM, to_wstring("Sentence Momentum (giữ tiếng Anh trong câu song ngữ)").as_ptr());
        let allow_foreign = STATE.with(|s| s.try_borrow().ok().map(|st| st.engine.allow_foreign_consonants()).unwrap_or(true));
        AppendMenuW(advanced_sub, MF_STRING | if allow_foreign { MF_CHECKED } else { 0 }, ID_TOGGLE_FOREIGN_CONSONANTS, to_wstring("Phụ âm đầu mở rộng (f, j, w, z, dz)").as_ptr());
        AppendMenuW(advanced_sub, MF_STRING | if math_context { MF_CHECKED } else { 0 }, ID_TOGGLE_MATH_CONTEXT, to_wstring("Math Context (giữ tiếng Anh sau sin/cos/tan)").as_ptr());
        AppendMenuW(advanced_sub, MF_STRING | if collision_prefers_vietnamese { MF_CHECKED } else { 0 }, ID_TOGGLE_COLLISION_VIETNAMESE, to_wstring("Ưu tiên tiếng Việt khi từ va chạm (list → lít)").as_ptr());
        AppendMenuW(advanced_sub, MF_STRING | if frequency_disambiguation { MF_CHECKED } else { 0 }, ID_TOGGLE_FREQUENCY_DISAMBIGUATION, to_wstring("Phân giải va chạm theo tần suất (thử nghiệm)").as_ptr());
        AppendMenuW(advanced_sub, MF_SEPARATOR, 0, null_mut());
        let quick_sub = CreatePopupMenu();
        AppendMenuW(quick_sub, MF_STRING | if bracket { MF_CHECKED } else { 0 }, ID_TOGGLE_BRACKET, to_wstring("Gõ [ ] thành ơ ư").as_ptr());
        AppendMenuW(quick_sub, MF_SEPARATOR, 0, null_mut());
        AppendMenuW(quick_sub, MF_STRING | if quick_telex { MF_CHECKED } else { 0 }, ID_TOGGLE_QUICK_TELEX, to_wstring("Quick Telex (cc->ch, kk->kh, tt->th...)").as_ptr());
        AppendMenuW(quick_sub, MF_STRING | if quick_start { MF_CHECKED } else { 0 }, ID_TOGGLE_QUICK_START, to_wstring("Phụ âm đầu nhanh (f->ph, j->gi, w->qu)").as_ptr());
        AppendMenuW(quick_sub, MF_STRING | if quick_end { MF_CHECKED } else { 0 }, ID_TOGGLE_QUICK_END, to_wstring("Phụ âm cuối nhanh (g->ng, h->nh, k->ch)").as_ptr());
        AppendMenuW(advanced_sub, MF_POPUP, quick_sub as usize, to_wstring("Tùy chọn Tốc ký...").as_ptr());
        AppendMenuW(menu, MF_POPUP, advanced_sub as usize, to_wstring("Tính năng nâng cao").as_ptr());

        // 5. Gõ tắt & Từ điển (ít thay đổi)
        let macro_dict_sub = CreatePopupMenu();
        AppendMenuW(macro_dict_sub, MF_STRING | if macro_en { MF_CHECKED } else { 0 }, ID_TOGGLE_MACRO, to_wstring("Bật Gõ Tắt (Macro)").as_ptr());
        AppendMenuW(macro_dict_sub, MF_STRING, ID_ADD_MACRO, to_wstring("➕ Thêm Gõ Tắt mới...").as_ptr());
        AppendMenuW(macro_dict_sub, MF_STRING, ID_OPEN_MACROS, to_wstring("Chỉnh sửa bảng Gõ Tắt (macros.conf)...").as_ptr());
        AppendMenuW(macro_dict_sub, MF_SEPARATOR, 0, null_mut());
        AppendMenuW(macro_dict_sub, MF_STRING | if dict_en { MF_CHECKED } else { 0 }, ID_TOGGLE_DICT, to_wstring("Bật Từ Điển Cá Nhân").as_ptr());
        AppendMenuW(macro_dict_sub, MF_STRING, ID_OPEN_DICT, to_wstring("Chỉnh sửa Từ Điển Cá Nhân (dictionary.conf)...").as_ptr());
        AppendMenuW(macro_dict_sub, MF_SEPARATOR, 0, null_mut());
        AppendMenuW(macro_dict_sub, MF_STRING, ID_RELOAD_FILES, to_wstring("Nạp lại Gõ Tắt & Từ Điển").as_ptr());
        AppendMenuW(macro_dict_sub, MF_SEPARATOR, 0, null_mut());
        let habit_sub = CreatePopupMenu();
        AppendMenuW(habit_sub, MF_STRING | if habit_en { MF_CHECKED } else { 0 }, ID_TOGGLE_HABIT_LEARNING, to_wstring("Bật Tự Động Học Sửa Từ").as_ptr());
        AppendMenuW(habit_sub, MF_SEPARATOR, 0, null_mut());
        let cur_th_label = format!("Ngưỡng học hiện tại: [{} lần sửa/xoá]", habit_threshold);
        AppendMenuW(habit_sub, MF_STRING | MF_GRAYED, 0, to_wstring(&cur_th_label).as_ptr());
        AppendMenuW(habit_sub, MF_STRING | if habit_threshold == 2 { MF_CHECKED } else { 0 }, ID_HABIT_THRESHOLD_2, to_wstring("2 lần (Nhanh nhất)").as_ptr());
        AppendMenuW(habit_sub, MF_STRING | if habit_threshold == 3 { MF_CHECKED } else { 0 }, ID_HABIT_THRESHOLD_3, to_wstring("3 lần").as_ptr());
        AppendMenuW(habit_sub, MF_STRING | if habit_threshold == 4 { MF_CHECKED } else { 0 }, ID_HABIT_THRESHOLD_4, to_wstring("4 lần (Khuyên dùng)").as_ptr());
        AppendMenuW(habit_sub, MF_STRING | if habit_threshold == 5 { MF_CHECKED } else { 0 }, ID_HABIT_THRESHOLD_5, to_wstring("5 lần (An toàn)").as_ptr());
        AppendMenuW(habit_sub, MF_STRING | if habit_threshold == 6 { MF_CHECKED } else { 0 }, ID_HABIT_THRESHOLD_6, to_wstring("6 lần").as_ptr());
        AppendMenuW(habit_sub, MF_STRING | if habit_threshold == 8 { MF_CHECKED } else { 0 }, ID_HABIT_THRESHOLD_8, to_wstring("8 lần").as_ptr());
        AppendMenuW(macro_dict_sub, MF_POPUP, habit_sub as usize, to_wstring("Học thói quen sửa từ (Adaptive Learning)...").as_ptr());
        AppendMenuW(menu, MF_POPUP, macro_dict_sub as usize, to_wstring("Gõ tắt & Từ điển").as_ptr());

        AppendMenuW(menu, MF_SEPARATOR, 0, null_mut());

        // 6. Bảng điều khiển
        AppendMenuW(menu, MF_STRING, ID_OPEN_SETTINGS, to_wstring("Mở Bảng Điều Khiển...").as_ptr());
        AppendMenuW(menu, MF_SEPARATOR, 0, null_mut());

        // 7. Hệ thống & Gỡ lỗi (ít dùng)
        let system_sub = CreatePopupMenu();
        let autorun_on = is_autorun_enabled();
        AppendMenuW(system_sub, MF_STRING | if autorun_on { MF_CHECKED } else { 0 }, ID_TOGGLE_AUTORUN, to_wstring("Khởi động cùng Windows").as_ptr());
        AppendMenuW(system_sub, MF_SEPARATOR, 0, null_mut());
        AppendMenuW(system_sub, MF_STRING, ID_CHECK_UPDATE, to_wstring("Kiểm tra bản cập nhật mới...").as_ptr());
        AppendMenuW(system_sub, MF_STRING, ID_ABOUT, to_wstring("Thông tin VnCharKey (About)...").as_ptr());
        AppendMenuW(system_sub, MF_SEPARATOR, 0, null_mut());
        AppendMenuW(system_sub, MF_STRING, ID_RESET_DEFAULTS, to_wstring("Khôi phục mặc định").as_ptr());
        AppendMenuW(menu, MF_POPUP, system_sub as usize, to_wstring("Hệ thống").as_ptr());

        let debug_sub = CreatePopupMenu();
        AppendMenuW(debug_sub, MF_STRING, ID_LIVE_INSPECTOR, to_wstring("Live Inspector...").as_ptr());
        let allow_backtick_checked = STATE.with(|s| s.borrow().engine.allow_vietnamese_in_backtick());
        AppendMenuW(debug_sub, if allow_backtick_checked { MF_STRING | MF_CHECKED } else { MF_STRING }, ID_ALLOW_VIETNAMESE_IN_BACKTICK, to_wstring("Cho phép gõ Tiếng Việt trong `backtick` / ```code```").as_ptr());
        let trace_checked = STATE.with(|s| s.borrow().tracing_enabled);
        AppendMenuW(debug_sub, if trace_checked { MF_STRING | MF_CHECKED } else { MF_STRING }, ID_TOGGLE_TRACE_LOG, to_wstring("Ghi Trace Log (Debug)").as_ptr());
        AppendMenuW(debug_sub, MF_STRING, ID_EXPORT_DEBUG_LOGS, to_wstring("Export Debug Logs...").as_ptr());
        AppendMenuW(menu, MF_POPUP, debug_sub as usize, to_wstring("Gỡ lỗi").as_ptr());

        AppendMenuW(menu, MF_SEPARATOR, 0, null_mut());

        // 8. Thoát
        AppendMenuW(menu, MF_STRING, ID_TRAY_EXIT, to_wstring("Thoát vnchKey").as_ptr());

        let mut pt = POINT { x: 0, y: 0 };
        GetCursorPos(&mut pt);

        // Microsoft Knowledge Base (Q139526): To ensure TrackPopupMenu dismisses correctly
        // when the user clicks on another window or app outside the menu, the calling window
        // must be set as foreground window BEFORE calling TrackPopupMenu, and a WM_NULL message
        // must be posted to force an asynchronous task switch.
        SetForegroundWindow(hwnd);

        let cmd = TrackPopupMenu(
            menu,
            TPM_BOTTOMALIGN | TPM_LEFTALIGN | TPM_RETURNCMD | TPM_NONOTIFY,
            pt.x,
            pt.y,
            0,
            hwnd,
            null_mut(),
        );
        PostMessageW(hwnd, WM_NULL, 0, 0);
        DestroyMenu(menu);

        if cmd != 0 {
            SendMessageW(hwnd, WM_COMMAND, cmd as usize, 0);
        }
    }

    pub unsafe extern "system" fn wnd_proc(
        hwnd: HWND,
        msg: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        match msg {
            WM_TRAYICON => {
                let event = (lparam & 0xFFFF) as u32;
                if event == WM_RBUTTONUP {
                    show_context_menu(hwnd);
                } else if event == WM_LBUTTONUP {
                    // Left click on tray icon toggles Vietnamese / English immediately
                    STATE.with(|s| {
                        if let Ok(mut st) = s.try_borrow_mut() {
                            st.enabled = !st.enabled;
                            if st.per_app && !st.current_app.is_empty() {
                                let cur_app = st.current_app.clone();
                                let enabled = st.enabled;
                                st.app_states.insert(cur_app, enabled);
                            }
                            st.engine.reset();
                        st.caret_back = 0;
                            update_tray_tooltip(hwnd, st.enabled, st.method);
                        }
                    });
                }
                0
            }
            WM_COMMAND => {
                let id = (wparam & 0xFFFF) as usize;
                let mut record_dialog: Option<(&str, &str)> = None;
                STATE.with(|s| {
                    let Ok(mut st) = s.try_borrow_mut() else { return; };
                    match id {
                        ID_TRAY_TOGGLE => {
                            st.enabled = !st.enabled;
                            if st.per_app && !st.current_app.is_empty() {
                                let cur_app = st.current_app.clone();
                                let enabled = st.enabled;
                                st.app_states.insert(cur_app, enabled);
                            }
                            st.engine.reset();
                        st.caret_back = 0;
                            update_tray_tooltip(hwnd, st.enabled, st.method);
                        }
                        ID_TOGGLE_PER_APP => {
                            st.per_app = !st.per_app;
                            save_app_config(&st);
                        }
                        ID_TOGGLE_EXCLUDE_APP => {
                            let cur = st.current_app.clone();
                            if !cur.is_empty() {
                                if let Some(pos) = st.excluded_apps.iter().position(|a| a.eq_ignore_ascii_case(&cur)) {
                                    st.excluded_apps.remove(pos);
                                } else {
                                    st.excluded_apps.push(cur);
                                    st.enabled = false;
                                    st.engine.reset();
                        st.caret_back = 0;
                                    update_tray_tooltip(hwnd, st.enabled, st.method);
                                }
                                save_app_config(&st);
                            }
                        }
                        id @ 1200..=1299 => {
                            let idx = id - 1200;
                            if idx < st.excluded_apps.len() {
                                st.excluded_apps.remove(idx);
                                save_app_config(&st);
                            }
                        }
                        ID_METHOD_AUTO => {
                            st.method = InputMethod::Auto;
                            st.engine.set_method(InputMethod::Auto);
                            update_tray_tooltip(hwnd, st.enabled, st.method);
                            save_app_config(&st);
                        }
                        ID_METHOD_TELEX => {
                            st.method = InputMethod::Telex;
                            st.engine.set_method(InputMethod::Telex);
                            update_tray_tooltip(hwnd, st.enabled, st.method);
                            save_app_config(&st);
                        }
                        ID_METHOD_VNI => {
                            st.method = InputMethod::Vni;
                            st.engine.set_method(InputMethod::Vni);
                            update_tray_tooltip(hwnd, st.enabled, st.method);
                            save_app_config(&st);
                        }
                        ID_METHOD_SIMPLETELEX => {
                            st.method = InputMethod::SimpleTelex;
                            st.engine.set_method(InputMethod::SimpleTelex);
                            update_tray_tooltip(hwnd, st.enabled, st.method);
                            save_app_config(&st);
                        }
                        ID_TONE_MODERN => {
                            st.tone_style = ToneStyle::Modern;
                            st.engine.set_tone_style(ToneStyle::Modern);
                            save_app_config(&st);
                        }
                        ID_TONE_CLASSIC => {
                            st.tone_style = ToneStyle::Classic;
                            st.engine.set_tone_style(ToneStyle::Classic);
                            save_app_config(&st);
                        }
                        ID_CHARSET_NFC => {
                            st.charset = Charset::Unicode;
                            st.engine.set_charset(Charset::Unicode);
                            save_app_config(&st);
                        }
                        ID_CHARSET_NFD => {
                            st.charset = Charset::UnicodeComposite;
                            st.engine.set_charset(Charset::UnicodeComposite);
                            save_app_config(&st);
                        }
                        ID_SHORTCUT_CTRL_SHIFT => {
                            st.shortcut = CustomShortcut::from_modifiers_and_key(true, true, false, false, 0);
                            save_shortcut_config(&st.shortcut, &st.flip_shortcut);
                        }
                        ID_SHORTCUT_ALT_Z => {
                            st.shortcut = CustomShortcut::from_modifiers_and_key(false, false, true, false, 'Z' as u16);
                            save_shortcut_config(&st.shortcut, &st.flip_shortcut);
                        }
                        ID_SHORTCUT_CTRL_SPACE => {
                            st.shortcut = CustomShortcut::from_modifiers_and_key(true, false, false, false, VK_SPACE);
                            save_shortcut_config(&st.shortcut, &st.flip_shortcut);
                        }
                        ID_SHORTCUT_WIN_SPACE => {
                            st.shortcut = CustomShortcut::from_modifiers_and_key(false, false, false, true, VK_SPACE);
                            save_shortcut_config(&st.shortcut, &st.flip_shortcut);
                        }
                        ID_SHORTCUT_DISABLED => {
                            st.shortcut = CustomShortcut::disabled();
                            save_shortcut_config(&st.shortcut, &st.flip_shortcut);
                        }
                        ID_SHORTCUT_RECORD => {
                            st.recording_mode = RecordingMode::ToggleShortcut;
                            st.chord_armed = false;
                            st.other_key_during_chord = false;
                            record_dialog = Some((
                                "Đang ở chế độ Đặt Phím Tắt Chuyển Việt/Anh!\n\n\
                                 1. Bấm tổ hợp phím bạn muốn đặt (ví dụ: Ctrl+Alt+V, Win+Shift+Space, Alt+Shift,...).\n\
                                 2. Hoặc bấm phím Esc để Hủy bỏ.\n\n\
                                 Bấm OK rồi bấm tổ hợp phím ngay trên bàn phím của bạn.",
                                "Cài đặt Phím tắt Tự do - VnCharKey",
                            ));
                        }
                        ID_FLIP_CTRL_SHIFT_Z => {
                            st.flip_shortcut = CustomShortcut::from_modifiers_and_key(true, true, false, false, 'Z' as u16);
                            save_shortcut_config(&st.shortcut, &st.flip_shortcut);
                        }
                        ID_FLIP_ALT_X => {
                            st.flip_shortcut = CustomShortcut::from_modifiers_and_key(false, false, true, false, 'X' as u16);
                            save_shortcut_config(&st.shortcut, &st.flip_shortcut);
                        }
                        ID_FLIP_CTRL_ALT_Z => {
                            st.flip_shortcut = CustomShortcut::from_modifiers_and_key(true, false, true, false, 'Z' as u16);
                            save_shortcut_config(&st.shortcut, &st.flip_shortcut);
                        }
                        ID_FLIP_DISABLED => {
                            st.flip_shortcut = CustomShortcut::disabled();
                            save_shortcut_config(&st.shortcut, &st.flip_shortcut);
                        }
                        ID_FLIP_RECORD => {
                            st.recording_mode = RecordingMode::FlipShortcut;
                            st.chord_armed = false;
                            st.other_key_during_chord = false;
                            record_dialog = Some((
                                "Đang ở chế độ Đặt Phím Tắt Đảo Từ (Flip Word)!\n\n\
                                 1. Bấm tổ hợp phím kèm chữ/số bạn muốn đặt (ví dụ: Alt+X, Ctrl+Alt+Z, Ctrl+Shift+F,...).\n\
                                 2. Hoặc bấm phím Esc để Hủy bỏ.\n\n\
                                 Bấm OK rồi bấm tổ hợp phím ngay trên bàn phím của bạn.",
                                "Cài đặt Phím tắt Đảo Từ - VnCharKey",
                            ));
                        }
                        ID_TOGGLE_SPELLCHECK => {
                            let val = !st.spell_check;
                            st.spell_check = val;
                            st.engine.set_spell_check(val);
                            save_app_config(&st);
                        }
                        ID_TOGGLE_AUTORESTORE => {
                            let val = !st.auto_restore;
                            st.auto_restore = val;
                            st.engine.set_auto_restore_english(val);
                            save_app_config(&st);
                        }
                        ID_TOGGLE_ESCRESTORE => {
                            st.esc_restore = !st.esc_restore;
                            save_app_config(&st);
                        }
                        ID_TOGGLE_BRACKET => {
                            let val = !st.bracket_transform;
                            st.bracket_transform = val;
                            st.engine.set_bracket_transform(val);
                            save_app_config(&st);
                        }
                        ID_TOGGLE_CASE_ANCHOR => {
                            let val = !st.engine.initial_case_anchor();
                            st.engine.set_initial_case_anchor(val);
                            save_app_config(&st);
                        }
                        ID_TOGGLE_DEV_MODE => {
                            let val = !st.engine.developer_mode();
                            st.engine.set_developer_mode(val);
                            save_app_config(&st);
                        }
                        ID_TOGGLE_SENTENCE_MOMENTUM => {
                            let val = !st.engine.sentence_momentum();
                            st.engine.set_sentence_momentum(val);
                            save_app_config(&st);
                        }
                        ID_TOGGLE_FOREIGN_CONSONANTS => {
                            let val = !st.engine.allow_foreign_consonants();
                            st.engine.set_allow_foreign_consonants(val);
                            save_app_config(&st);
                        }
                        ID_TOGGLE_MATH_CONTEXT => {
                            let val = !st.engine.math_context();
                            st.engine.set_math_context(val);
                            save_app_config(&st);
                        }
                        ID_TOGGLE_COLLISION_VIETNAMESE => {
                            let val = !st.engine.collision_prefers_vietnamese();
                            st.engine.set_collision_prefers_vietnamese(val);
                            save_app_config(&st);
                        }
                        ID_TOGGLE_FREQUENCY_DISAMBIGUATION => {
                            let val = !st.engine.frequency_disambiguation();
                            st.engine.set_frequency_disambiguation(val);
                            save_app_config(&st);
                        }
                        ID_TOGGLE_QUICK_TELEX => {
                            let val = !st.engine.quick_telex();
                            st.engine.set_quick_telex(val);
                            save_app_config(&st);
                        }
                        ID_TOGGLE_QUICK_START => {
                            let val = !st.engine.quick_start_consonant();
                            st.engine.set_quick_start_consonant(val);
                            save_app_config(&st);
                        }
                        ID_TOGGLE_QUICK_END => {
                            let val = !st.engine.quick_end_consonant();
                            st.engine.set_quick_end_consonant(val);
                            save_app_config(&st);
                        }
                        ID_TOGGLE_MACRO => {
                            let val = !st.macro_enabled;
                            st.macro_enabled = val;
                            st.engine.set_enable_macro(val);
                            save_app_config(&st);
                        }
                        ID_OPEN_MACROS => {
                            open_file_in_notepad(macros_path());
                        }
                        ID_TOGGLE_DICT => {
                            let val = !st.dict_enabled;
                            st.dict_enabled = val;
                            st.engine.set_enable_dictionary(val);
                            save_app_config(&st);
                        }
                        ID_OPEN_DICT => {
                            open_file_in_notepad(dict_path());
                        }
                        ID_RELOAD_FILES => {
                            reload_files(&mut st.engine);
                        }
                        ID_OPEN_SETTINGS => {
                            open_settings_panel();
                        }
                        ID_TOGGLE_HABIT_LEARNING => {
                            let val = !st.engine.habit_learning_enabled();
                            st.engine.set_habit_learning_enabled(val);
                            save_app_config(&st);
                        }
                        ID_HABIT_THRESHOLD_2 => {
                            st.engine.set_habit_promote_threshold(2);
                            save_app_config(&st);
                        }
                        ID_HABIT_THRESHOLD_3 => {
                            st.engine.set_habit_promote_threshold(3);
                            save_app_config(&st);
                        }
                        ID_HABIT_THRESHOLD_4 => {
                            st.engine.set_habit_promote_threshold(4);
                            save_app_config(&st);
                        }
                        ID_HABIT_THRESHOLD_5 => {
                            st.engine.set_habit_promote_threshold(5);
                            save_app_config(&st);
                        }
                        ID_HABIT_THRESHOLD_6 => {
                            st.engine.set_habit_promote_threshold(6);
                            save_app_config(&st);
                        }
                        ID_HABIT_THRESHOLD_8 => {
                            st.engine.set_habit_promote_threshold(8);
                            save_app_config(&st);
                        }
                        ID_TOGGLE_AUTORUN => {
                            let current = is_autorun_enabled();
                            set_autorun_enabled(!current);
                        }
                        ID_CHECK_UPDATE => {
                            check_for_updates(hwnd, false);
                        }
                        ID_RESET_DEFAULTS => {
                            let _ = std::fs::remove_file(config_path());
                            st.engine = Engine::new(EngineConfig::default());
                            st.enabled = true;
                            st.method = InputMethod::Auto;
                            st.charset = Charset::Unicode;
                            st.tone_style = ToneStyle::Classic;
                            save_app_config(&st);
                            update_tray_tooltip(hwnd, st.enabled, st.method);
                        }
                        ID_TRAY_EXIT => {
                            remove_tray_icon(hwnd);
                            PostQuitMessage(0);
                        }
                        _ => {}
                    }
                });
                if id == ID_ADD_MACRO {
                    show_add_macro_dialog(hwnd);
                } else if id == ID_ABOUT {
                    show_about_dialog(hwnd);
                } else if id == ID_LIVE_INSPECTOR {
                    let info = STATE.with(|s| {
                        let b = s.borrow();
                        let st = b.engine.stats();
                        format!(
                            "{}\n\nThống kê hiệu suất (TypingStats):\nTừ đã gõ: {} | Khôi phục EN: {} | Macro: {} | Phím tiết kiệm: {}",
                            b.engine.inspect_state(),
                            st.words_typed,
                            st.english_restored,
                            st.macros_expanded,
                            st.keystrokes_saved
                        )
                    });
                    let title = to_wstring("VnCharKey - Live Inspector (Debug)");
                    let body = to_wstring(&info);
                    MessageBoxW(hwnd, body.as_ptr(), title.as_ptr(), MB_OK | MB_ICONINFORMATION);
                } else if id == ID_ALLOW_VIETNAMESE_IN_BACKTICK {
                    STATE.with(|s| {
                        let mut b = s.borrow_mut();
                        let next = !b.engine.allow_vietnamese_in_backtick();
                        b.engine.set_allow_vietnamese_in_backtick(next);
                        save_app_config(&b);
                    });
                } else if id == ID_TOGGLE_TRACE_LOG {
                    let enabled = STATE.with(|s| {
                        let mut b = s.borrow_mut();
                        b.tracing_enabled = !b.tracing_enabled;
                        if b.tracing_enabled {
                            b.trace_log.clear();
                        }
                        b.tracing_enabled
                    });
                    let msg = if enabled {
                        "Đã BẬT ghi Trace Log (tối đa 200 phím gần nhất)."
                    } else {
                        "Đã TẮT ghi Trace Log."
                    };
                    MessageBoxW(
                        hwnd,
                        to_wstring(msg).as_ptr(),
                        to_wstring("VnCharKey - Trace Log").as_ptr(),
                        MB_OK | MB_ICONINFORMATION,
                    );
                } else if id == ID_EXPORT_DEBUG_LOGS {
                    let content = STATE.with(|s| {
                        let b = s.borrow();
                        let st = b.engine.stats();
                        let mut out = String::from("=== VnCharKey Windows Debug Log Export ===\n");
                        out.push_str(&format!(
                            "Stats: Từ đã gõ: {} | Khôi phục EN: {} | Macro: {} | Phím tiết kiệm: {}\n",
                            st.words_typed, st.english_restored, st.macros_expanded, st.keystrokes_saved
                        ));
                        out.push_str("------------------------------------------\n\n--- Live Inspector Trace ---\n");
                        if b.trace_log.is_empty() {
                            out.push_str("(No trace entries recorded)\n");
                        } else {
                            for line in &b.trace_log {
                                out.push_str(line);
                                out.push('\n');
                            }
                        }
                        out.push_str("\n--- End of Log ---\n");
                        out
                    });
                    let path = std::env::temp_dir().join("vncharkey-debug.log");
                    let msg = if std::fs::write(&path, content).is_ok() {
                        format!("Đã xuất nhật ký gỡ lỗi ra:\n{}", path.display())
                    } else {
                        "Không thể xuất nhật ký gỡ lỗi!".to_string()
                    };
                    MessageBoxW(
                        hwnd,
                        to_wstring(&msg).as_ptr(),
                        to_wstring("VnCharKey - Export Debug Logs").as_ptr(),
                        MB_OK | MB_ICONINFORMATION,
                    );
                }
                if let Some((body, title)) = record_dialog {
                    MessageBoxW(
                        hwnd,
                        to_wstring(body).as_ptr(),
                        to_wstring(title).as_ptr(),
                        MB_OK | MB_ICONINFORMATION,
                    );
                }
                0
            }
            WM_APP_RELOAD_MACROS => {
                let cur_mtime = macros_path().metadata().and_then(|m| m.modified()).ok();
                STATE.with(|s| {
                    if let Ok(mut st) = s.try_borrow_mut() {
                        if cur_mtime.is_some() && cur_mtime != st.last_macros_mtime {
                            st.last_macros_mtime = cur_mtime;
                            if let Some(p) = macros_path().to_str() {
                                st.engine.load_macros_from_file(p);
                            }
                        }
                    }
                });
                0
            }
            WM_APP_RELOAD_CONFIG => {
                let (sc, flip_sc) = load_shortcut_config();
                STATE.with(|s| {
                    if let Ok(mut st) = s.try_borrow_mut() {
                        st.shortcut = sc;
                        st.flip_shortcut = flip_sc;
                        load_full_config(&mut st);
                        reload_files(&mut st.engine);
                        update_tray_tooltip(hwnd, st.enabled, st.method);
                    }
                });
                0
            }
            WM_TIMER => {
                if wparam == TRAY_RETRY_TIMER_ID {
                    if add_tray_icon(hwnd) {
                        windows_sys::Win32::UI::WindowsAndMessaging::KillTimer(hwnd, TRAY_RETRY_TIMER_ID);
                        STATE.with(|s| {
                            if let Ok(st) = s.try_borrow() {
                                update_tray_tooltip(hwnd, st.enabled, st.method);
                            }
                        });
                    }
                    return 0;
                }
                DefWindowProcW(hwnd, msg, wparam, lparam)
            }
            WM_DESTROY => {
                remove_tray_icon(hwnd);
                PostQuitMessage(0);
                0
            }
            _ => {
                let tb_msg = WM_TASKBARCREATED.load(std::sync::atomic::Ordering::Relaxed);
                if tb_msg != 0 && msg == tb_msg {
                    if !add_tray_icon(hwnd) {
                        windows_sys::Win32::UI::WindowsAndMessaging::SetTimer(hwnd, TRAY_RETRY_TIMER_ID, 1000, None);
                    } else {
                        STATE.with(|s| {
                            if let Ok(st) = s.try_borrow() {
                                update_tray_tooltip(hwnd, st.enabled, st.method);
                            }
                        });
                    }
                    return 0;
                }
                DefWindowProcW(hwnd, msg, wparam, lparam)
            }
        }
    }

    unsafe fn get_process_name_for_hwnd(hwnd: HWND) -> Option<String> {
        let mut pid: u32 = 0;
        windows_sys::Win32::UI::WindowsAndMessaging::GetWindowThreadProcessId(hwnd, &mut pid);
        if pid == 0 {
            return None;
        }

        let h_proc = OpenProcess(PROCESS_QUERY_INFORMATION | PROCESS_VM_READ, 0, pid);
        if h_proc.is_null() {
            return None;
        }

        let mut buf = [0u16; 260];
        let len = GetModuleBaseNameW(h_proc, null_mut(), buf.as_mut_ptr(), buf.len() as u32);
        windows_sys::Win32::Foundation::CloseHandle(h_proc);

        if len > 0 {
            let name = String::from_utf16_lossy(&buf[..len as usize]).to_lowercase();
            Some(name)
        } else {
            None
        }
    }

    unsafe extern "system" fn win_event_proc(
        _h_win_event_hook: HWINEVENTHOOK,
        event: u32,
        hwnd: HWND,
        id_object: i32,
        id_child: i32,
        _id_event_thread: u32,
        _dwms_event_time: u32,
    ) {
        if event == EVENT_SYSTEM_FOREGROUND && id_object == OBJID_WINDOW && id_child == 0 {
            if hwnd.is_null() || IsWindow(hwnd) == 0 {
                return;
            }

            if let Some(proc_name) = get_process_name_for_hwnd(hwnd) {
                // Ignore our own process
                if proc_name.contains("vncharkey") {
                    return;
                }

                STATE.with(|s| {
                    if let Ok(mut st) = s.try_borrow_mut() {
                        let app_changed = st.current_app != proc_name;
                        if !app_changed {
                            return;
                        }

                        // Reset composition buffer on app switch. This prevents stale
                        // engine/screen desync (e.g. caret moved or text mutated by the
                        // previous app) from leaking into the newly focused app.
                        st.engine.reset();
                        st.caret_back = 0;

                        if !st.per_app {
                            st.current_app = proc_name;
                            return;
                        }

                        // Save current app's state if we are leaving it
                        if !st.current_app.is_empty() {
                            let cur_app = st.current_app.clone();
                            let enabled = st.enabled;
                            st.app_states.insert(cur_app, enabled);
                        }

                        st.current_app = proc_name.clone();

                        // Restore state for newly focused app (excluded apps always force false)
                        let is_excluded = st.excluded_apps.iter().any(|a| a.eq_ignore_ascii_case(&proc_name));
                        let next_state = if is_excluded {
                            false
                        } else {
                            *st.app_states.get(&proc_name).unwrap_or(&true)
                        };
                        if st.enabled != next_state {
                            st.enabled = next_state;
                            let h = st.hwnd;
                            let m = st.method;
                            update_tray_tooltip(h, next_state, m);
                        }
                    }
                });
            }
        }
    }

    pub unsafe fn run() {
        ensure_config_files();
        let (initial_shortcut, initial_flip_shortcut) = load_shortcut_config();
        STATE.with(|s| {
            if let Ok(mut st) = s.try_borrow_mut() {
                st.shortcut = initial_shortcut;
                st.flip_shortcut = initial_flip_shortcut;
                load_full_config(&mut st);
                reload_files(&mut st.engine);
            }
        });

        let hinstance = GetModuleHandleW(null_mut());
        let class_name = to_wstring("VnCharKeyHiddenWindowClass");

        let wc = WNDCLASSW {
            style: 0,
            lpfnWndProc: Some(wnd_proc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: hinstance,
            hIcon: LoadIconW(null_mut(), IDI_APPLICATION),
            hCursor: LoadCursorW(null_mut(), IDC_ARROW),
            hbrBackground: null_mut(),
            lpszMenuName: null_mut(),
            lpszClassName: class_name.as_ptr(),
        };

        RegisterClassW(&wc);

        let hwnd = CreateWindowExW(
            0,
            class_name.as_ptr(),
            to_wstring("VnCharKey").as_ptr(),
            0,
            0,
            0,
            0,
            0,
            HWND_MESSAGE,
            null_mut(),
            hinstance,
            null_mut(),
        );

        STATE.with(|s| {
            if let Ok(mut st) = s.try_borrow_mut() {
                st.hwnd = hwnd;
            }
        });
        let tb_msg_name = to_wstring("TaskbarCreated");
        let tb_msg = windows_sys::Win32::UI::WindowsAndMessaging::RegisterWindowMessageW(tb_msg_name.as_ptr());
        WM_TASKBARCREATED.store(tb_msg, std::sync::atomic::Ordering::Relaxed);

        if !add_tray_icon(hwnd) {
            windows_sys::Win32::UI::WindowsAndMessaging::SetTimer(hwnd, TRAY_RETRY_TIMER_ID, 1000, None);
        }
        // Event-driven filesystem watcher (0% CPU when idle) for macros.conf changes
        let hwnd_watch = hwnd as usize;
        std::thread::spawn(move || {
            let dir = config_dir();
            let _ = std::fs::create_dir_all(&dir);
            if let Some(dir_str) = dir.to_str() {
                let dir_w = to_wstring(dir_str);
                let handle = FindFirstChangeNotificationW(
                    dir_w.as_ptr(),
                    0,
                    FILE_NOTIFY_CHANGE_LAST_WRITE | FILE_NOTIFY_CHANGE_SIZE | FILE_NOTIFY_CHANGE_FILE_NAME,
                );
                if !handle.is_null() && handle != (-1isize as HANDLE) {
                    loop {
                        if WaitForSingleObject(handle, INFINITE) != 0 {
                            break;
                        }
                        PostMessageW(hwnd_watch as HWND, WM_APP_RELOAD_MACROS, 0, 0);
                        if FindNextChangeNotification(handle) == 0 {
                            break;
                        }
                    }
                }
            }
        });

        let kbd_hook = SetWindowsHookExW(WH_KEYBOARD_LL, Some(keyboard_hook_proc), hinstance, 0);
        let mouse_hook = SetWindowsHookExW(WH_MOUSE_LL, Some(mouse_hook_proc), hinstance, 0);

        // WinEventHook for tracking window focus changes (Per-App Input State)
        let event_hook = SetWinEventHook(
            EVENT_SYSTEM_FOREGROUND,
            EVENT_SYSTEM_FOREGROUND,
            null_mut(),
            Some(win_event_proc),
            0,
            0,
            WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS,
        );

        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            let (dlg_macro, dlg_about) = STATE.with(|s| {
                s.try_borrow()
                    .map(|st| (st.macro_dlg_hwnd, st.about_dlg_hwnd))
                    .unwrap_or((null_mut(), null_mut()))
            });
            if !dlg_macro.is_null() && IsWindow(dlg_macro) != 0 && IsDialogMessageW(dlg_macro, &msg) != 0 {
                continue;
            }
            if !dlg_about.is_null() && IsWindow(dlg_about) != 0 && IsDialogMessageW(dlg_about, &msg) != 0 {
                continue;
            }
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }

        if !event_hook.is_null() {
            UnhookWinEvent(event_hook);
        }
        if !kbd_hook.is_null() {
            UnhookWindowsHookEx(kbd_hook);
        }
        if !mouse_hook.is_null() {
            UnhookWindowsHookEx(mouse_hook);
        }
    }
}

#[cfg_attr(not(windows), allow(dead_code))]
fn add_or_update_macro_file(
    p: &std::path::Path,
    shortcut: &str,
    expansion: &str,
) -> std::io::Result<()> {
    let content = if p.exists() {
        std::fs::read_to_string(p).unwrap_or_default()
    } else {
        String::new()
    };
    let norm_shortcut = shortcut.trim();
    let norm_expansion = expansion.trim();
    if norm_shortcut.is_empty() || norm_expansion.is_empty() {
        return Ok(());
    }

    let mut lines: Vec<String> = Vec::new();
    let mut updated = false;

    for line in content.lines() {
        let trimmed = line.trim();
        if !trimmed.starts_with('#') && !trimmed.is_empty() {
            let pair = if let Some(p) = trimmed.split_once('=') {
                Some(p)
            } else if let Some(p) = trimmed.split_once(':') {
                Some(p)
            } else if let Some(p) = trimmed.split_once(';') {
                Some(p)
            } else {
                None
            };
            if let Some((k, _)) = pair {
                if k.trim().eq_ignore_ascii_case(norm_shortcut) {
                    lines.push(format!("{}={}", norm_shortcut, norm_expansion));
                    updated = true;
                    continue;
                }
            }
        }
        lines.push(line.to_string());
    }

    if !updated {
        if !lines.is_empty() && !lines.last().map(|l| l.trim().is_empty()).unwrap_or(false) {
            lines.push(String::new());
        }
        lines.push(format!("{}={}", norm_shortcut, norm_expansion));
    }

    let new_content = lines.join("\r\n") + "\r\n";
    std::fs::write(p, new_content)?;
    Ok(())
}

fn main() {
    #[cfg(windows)]
    {
        let args: Vec<String> = std::env::args().collect();
        if args.iter().any(|a| a == "--settings" || a == "-s") {
            unsafe {
                win_app::run_settings();
            }
            return;
        }

        unsafe {
            win_app::run();
        }
    }

    #[cfg(not(windows))]
    {
        println!("VnCharKey for Windows must be compiled targeting Windows (e.g. x86_64-pc-windows-msvc).");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add_or_update_macro_file() {
        let temp_dir = std::env::temp_dir().join(format!("vncharkey_test_{}", std::process::id()));
        let _ = std::fs::create_dir_all(&temp_dir);
        let file_path = temp_dir.join("macros.conf");

        // 1. Add new macro
        add_or_update_macro_file(&file_path, "vn", "Việt Nam").unwrap();
        let content = std::fs::read_to_string(&file_path).unwrap();
        assert!(content.contains("vn=Việt Nam"));

        // 2. Add second macro
        add_or_update_macro_file(&file_path, "idk", "Tôi không biết").unwrap();
        let content2 = std::fs::read_to_string(&file_path).unwrap();
        assert!(content2.contains("vn=Việt Nam"));
        assert!(content2.contains("idk=Tôi không biết"));

        // 3. Update existing macro (case-insensitive key)
        add_or_update_macro_file(&file_path, "IDK", "hông biết").unwrap();
        let content3 = std::fs::read_to_string(&file_path).unwrap();
        assert!(!content3.contains("Tôi không biết"));
        assert!(content3.contains("IDK=hông biết"));
        assert!(content3.contains("vn=Việt Nam"));

        let _ = std::fs::remove_dir_all(&temp_dir);
    }
}
