//! C ABI Bridge for Fcitx5 Addon Integration.
#![allow(clippy::missing_safety_doc)]

use std::ffi::{CStr, CString};
use std::os::raw::{c_char, c_int};
use vnchkey_core::{Engine, EngineConfig};

/// Opaque handle to the vnchKey Rust Engine.
pub struct Fcitx5VnchkeyContext {
    engine: Engine,
}

/// Initializes a new vnchKey engine instance.
#[no_mangle]
pub extern "C" fn fcitx5_vnchkey_init() -> *mut Fcitx5VnchkeyContext {
    fcitx5_vnchkey_init_with_method(0)
}

#[inline]
fn method_from_u32(method: u32) -> vnchkey_core::InputMethod {
    match method {
        1 => vnchkey_core::InputMethod::Telex,
        2 => vnchkey_core::InputMethod::Vni,
        3 => vnchkey_core::InputMethod::SimpleTelex,
        _ => vnchkey_core::InputMethod::Auto,
    }
}

#[inline]
fn method_to_u32(method: vnchkey_core::InputMethod) -> u32 {
    match method {
        vnchkey_core::InputMethod::Auto => 0,
        vnchkey_core::InputMethod::Telex => 1,
        vnchkey_core::InputMethod::Vni => 2,
        vnchkey_core::InputMethod::SimpleTelex => 3,
    }
}

/// Initializes a new vnchKey engine instance with a specific method (0 = Auto, 1 = Telex, 2 = VNI, 3 = SimpleTelex).
#[no_mangle]
pub extern "C" fn fcitx5_vnchkey_init_with_method(method: u32) -> *mut Fcitx5VnchkeyContext {
    let config = EngineConfig {
        method: method_from_u32(method),
        ..EngineConfig::default()
    };
    let ctx = Box::new(Fcitx5VnchkeyContext {
        engine: Engine::new(config),
    });
    Box::into_raw(ctx)
}

/// Frees a string allocated by Rust FFI.
#[no_mangle]
pub unsafe extern "C" fn fcitx5_vnchkey_free_string(s: *mut c_char) {
    if !s.is_null() {
        drop(CString::from_raw(s));
    }
}

/// Frees a vnchKey engine instance.
#[no_mangle]
pub unsafe extern "C" fn fcitx5_vnchkey_free(ctx: *mut Fcitx5VnchkeyContext) {
    if !ctx.is_null() {
        drop(Box::from_raw(ctx));
    }
}

/// Processes a single keystroke from Fcitx5.
/// Returns number of backspaces to emit and sets `out_commit`.
#[no_mangle]
pub unsafe extern "C" fn fcitx5_vnchkey_process_key(
    ctx: *mut Fcitx5VnchkeyContext,
    key_char: u32,
    timestamp_ms: f64,
    out_backspaces: *mut usize,
    out_commit: *mut *mut c_char,
) -> c_int {
    if !out_backspaces.is_null() {
        *out_backspaces = 0;
    }
    if !out_commit.is_null() {
        *out_commit = std::ptr::null_mut();
    }
    if ctx.is_null() {
        return 0;
    }

    let ctx = &mut *ctx;
    if let Some(ch) = char::from_u32(key_char) {
        let output = ctx.engine.process_key(ch, timestamp_ms);
        if !out_backspaces.is_null() {
            *out_backspaces = output.backspaces;
        }
        if !out_commit.is_null() {
            let c_str = CString::new(output.commit_text).unwrap_or_default();
            *out_commit = c_str.into_raw();
        }
        if output.consumed { 1 } else { 0 }
    } else {
        0
    }
}

/// Resets context state (e.g. when changing focused client).
#[no_mangle]
pub unsafe extern "C" fn fcitx5_vnchkey_reset(ctx: *mut Fcitx5VnchkeyContext) {
    if !ctx.is_null() {
        let ctx = &mut *ctx;
        ctx.engine.reset();
    }
}

/// Sets output character set (0: Unicode NFC, 1: Unicode Composite NFD).
#[no_mangle]
pub unsafe extern "C" fn fcitx5_vnchkey_set_charset(ctx: *mut Fcitx5VnchkeyContext, charset: u32) {
    if !ctx.is_null() {
        let ctx = &mut *ctx;
        ctx.engine.set_charset(match charset {
            1 => vnchkey_core::Charset::UnicodeComposite,
            _ => vnchkey_core::Charset::Unicode,
        });
    }
}

/// Handles physical Backspace pressed by the user.
/// Returns true if a previously completed word was reopened.
#[no_mangle]
pub unsafe extern "C" fn fcitx5_vnchkey_handle_backspace(ctx: *mut Fcitx5VnchkeyContext) -> bool {
    if !ctx.is_null() {
        let ctx = &mut *ctx;
        ctx.engine.handle_backspace()
    } else {
        false
    }
}

/// LabanKey-style post-commit caret editing.
/// Returns `true` if `caret_back` matched a committed word and an edit was produced.
#[no_mangle]
pub unsafe extern "C" fn fcitx5_vnchkey_edit_at_caret(
    ctx: *mut Fcitx5VnchkeyContext,
    caret_back: usize,
    ch: u32,
    out_backspaces: *mut usize,
    out_forward_deletes: *mut usize,
    out_commit: *mut *mut c_char,
    out_new_caret_back: *mut usize,
) -> bool {
    if ctx.is_null() {
        return false;
    }
    let ctx = &mut *ctx;
    let Some(c) = char::from_u32(ch) else {
        return false;
    };
    let Some(edit) = ctx.engine.edit_at_caret_diff(caret_back, c) else {
        return false;
    };
    if !out_backspaces.is_null() {
        *out_backspaces = edit.backspaces;
    }
    if !out_forward_deletes.is_null() {
        *out_forward_deletes = edit.forward_deletes;
    }
    if !out_new_caret_back.is_null() {
        *out_new_caret_back = edit.new_caret_back;
    }
    if !out_commit.is_null() {
        if let Ok(c_str) = CString::new(edit.commit_text) {
            *out_commit = c_str.into_raw();
        } else {
            *out_commit = std::ptr::null_mut();
        }
    }
    true
}

/// Returns the active composing word in the engine.
/// Must be freed with `fcitx5_vnchkey_free_string`.
#[no_mangle]
pub unsafe extern "C" fn fcitx5_vnchkey_get_current_word(
    ctx: *mut Fcitx5VnchkeyContext,
) -> *mut c_char {
    if !ctx.is_null() {
        let word = (*ctx).engine.current_word();
        let c_str = CString::new(word).unwrap_or_default();
        c_str.into_raw()
    } else {
        std::ptr::null_mut()
    }
}

/// Returns the last completed word if a word boundary (delimiter/macro/restore) was just reached.
/// Must be freed with `fcitx5_vnchkey_free_string`.
#[no_mangle]
pub unsafe extern "C" fn fcitx5_vnchkey_get_completed_word(
    ctx: *mut Fcitx5VnchkeyContext,
) -> *mut c_char {
    if !ctx.is_null() {
        if let Some(word) = (*ctx).engine.last_completed_word() {
            let c_str = CString::new(word).unwrap_or_default();
            c_str.into_raw()
        } else {
            std::ptr::null_mut()
        }
    } else {
        std::ptr::null_mut()
    }
}

/// Checks whether the engine has an active composing word.
#[no_mangle]
pub unsafe extern "C" fn fcitx5_vnchkey_has_active_word(
    ctx: *mut Fcitx5VnchkeyContext,
) -> bool {
    if !ctx.is_null() {
        (*ctx).engine.has_active_word()
    } else {
        false
    }
}

/// Flips the current composing word between processed Vietnamese and raw input strokes.
/// Returns 1 if flipped, and writes the required backspaces and replacement string.
#[no_mangle]
pub unsafe extern "C" fn fcitx5_vnchkey_flip_word(
    ctx: *mut Fcitx5VnchkeyContext,
    out_backspaces: *mut usize,
    out_commit: *mut *mut c_char,
) -> c_int {
    if !out_backspaces.is_null() {
        *out_backspaces = 0;
    }
    if !out_commit.is_null() {
        *out_commit = std::ptr::null_mut();
    }
    if ctx.is_null() {
        return 0;
    }
    let ctx = &mut *ctx;
    if let Some(output) = ctx.engine.flip_current_word() {
        if !out_backspaces.is_null() {
            *out_backspaces = output.backspaces;
        }
        if !out_commit.is_null() {
            let c_str = CString::new(output.commit_text).unwrap_or_default();
            *out_commit = c_str.into_raw();
        }
        1
    } else {
        0
    }
}

/// Attempts to undo the last macro expansion on Backspace.
/// Returns 1 if reverted, and writes the required backspaces and trigger string to out_commit.
#[no_mangle]
pub unsafe extern "C" fn fcitx5_vnchkey_undo_macro(
    ctx: *mut Fcitx5VnchkeyContext,
    out_backspaces: *mut usize,
    out_commit: *mut *mut c_char,
) -> c_int {
    if !out_backspaces.is_null() {
        *out_backspaces = 0;
    }
    if !out_commit.is_null() {
        *out_commit = std::ptr::null_mut();
    }
    if ctx.is_null() {
        return 0;
    }
    let ctx = &mut *ctx;
    if let Some((backspaces, commit)) = ctx.engine.undo_macro_expansion() {
        if !out_backspaces.is_null() {
            *out_backspaces = backspaces;
        }
        if !out_commit.is_null() {
            let c_str = CString::new(commit).unwrap_or_default();
            *out_commit = c_str.into_raw();
        }
        1
    } else {
        0
    }
}

/// Reverts the active composing word back to raw keystrokes on Escape (Dokey style).
/// Returns 1 if reverted, and writes the required backspaces and raw string to out_commit.
#[no_mangle]
pub unsafe extern "C" fn fcitx5_vnchkey_undo_escape(
    ctx: *mut Fcitx5VnchkeyContext,
    out_backspaces: *mut usize,
    out_commit: *mut *mut c_char,
) -> c_int {
    if !out_backspaces.is_null() {
        *out_backspaces = 0;
    }
    if !out_commit.is_null() {
        *out_commit = std::ptr::null_mut();
    }
    if ctx.is_null() {
        return 0;
    }
    let ctx = &mut *ctx;
    if let Some(output) = ctx.engine.undo_to_raw() {
        if !out_backspaces.is_null() {
            *out_backspaces = output.backspaces;
        }
        if !out_commit.is_null() {
            let c_str = CString::new(output.commit_text).unwrap_or_default();
            *out_commit = c_str.into_raw();
        }
        1
    } else {
        0
    }
}

/// Rescues a raw sentence or phrase (Ngó Sen Word Rescue / Cứu Chữ).
/// If any words were converted to accented Vietnamese, allocates out_rescued and returns 1.
#[no_mangle]
pub unsafe extern "C" fn fcitx5_vnchkey_rescue_sentence(
    ctx: *mut Fcitx5VnchkeyContext,
    text: *const c_char,
    out_rescued: *mut *mut c_char,
) -> c_int {
    if !out_rescued.is_null() {
        *out_rescued = std::ptr::null_mut();
    }
    if ctx.is_null() || text.is_null() || out_rescued.is_null() {
        return 0;
    }
    let ctx = &mut *ctx;
    if let Ok(c_str) = std::ffi::CStr::from_ptr(text).to_str() {
        if let Some(rescued) = ctx.engine.rescue_sentence(c_str) {
            let res_c = CString::new(rescued).unwrap_or_default();
            *out_rescued = res_c.into_raw();
            return 1;
        }
    }
    0
}

/// Applies a tone or diacritic key to a selected text (Selection Accent Rescue / Cứu Dấu).
/// If a valid accent modification occurred, allocates out_transformed and returns 1.
#[no_mangle]
pub unsafe extern "C" fn fcitx5_vnchkey_apply_accent_to_selection(
    ctx: *mut Fcitx5VnchkeyContext,
    selection: *const c_char,
    ch: u32,
    out_transformed: *mut *mut c_char,
) -> c_int {
    if !out_transformed.is_null() {
        *out_transformed = std::ptr::null_mut();
    }
    if ctx.is_null() || selection.is_null() || out_transformed.is_null() {
        return 0;
    }
    let ctx = &mut *ctx;
    let key_char = match char::from_u32(ch) {
        Some(c) => c,
        None => return 0,
    };
    if let Ok(c_str) = std::ffi::CStr::from_ptr(selection).to_str() {
        if let Some(transformed) = ctx.engine.apply_accent_to_selection(c_str, key_char) {
            let res_c = CString::new(transformed).unwrap_or_default();
            *out_transformed = res_c.into_raw();
            return 1;
        }
    }
    0
}

/// Loads custom macros from a configuration file.
#[no_mangle]
pub unsafe extern "C" fn fcitx5_vnchkey_load_macros(
    ctx: *mut Fcitx5VnchkeyContext,
    path: *const c_char,
) {
    if !ctx.is_null() && !path.is_null() {
        if let Ok(c_str) = std::ffi::CStr::from_ptr(path).to_str() {
            let ctx = &mut *ctx;
            ctx.engine.load_macros_from_file(c_str);
        }
    }
}

/// Loads custom user dictionary words from a configuration file.
/// Also configures the adaptive habit log (`<dict_path>.habit.log` with 100 MB cap) in the same directory.
#[no_mangle]
pub unsafe extern "C" fn fcitx5_vnchkey_load_dictionary(
    ctx: *mut Fcitx5VnchkeyContext,
    path: *const c_char,
) {
    if !ctx.is_null() && !path.is_null() {
        if let Ok(c_str) = std::ffi::CStr::from_ptr(path).to_str() {
            let ctx = &mut *ctx;
            ctx.engine.load_dictionary_from_file(c_str);
            let log_path = if let Some(parent) = std::path::Path::new(c_str).parent() {
                parent
                    .join("vnchkey-habit.log")
                    .to_string_lossy()
                    .to_string()
            } else {
                format!("{}.habit.log", c_str)
            };
            ctx.engine.set_habit_log_path(&log_path);
        }
    }
}

/// Configures the adaptive habit log file path explicitly (100 MB max size with FIFO rotation).
#[no_mangle]
pub unsafe extern "C" fn fcitx5_vnchkey_set_habit_log_path(
    ctx: *mut Fcitx5VnchkeyContext,
    path: *const c_char,
) {
    if !ctx.is_null() && !path.is_null() {
        if let Ok(c_str) = std::ffi::CStr::from_ptr(path).to_str() {
            let ctx = &mut *ctx;
            ctx.engine.set_habit_log_path(c_str);
        }
    }
}

/// Sets active input method (0 = Auto, 1 = Telex, 2 = VNI, 3 = SimpleTelex).
#[no_mangle]
pub unsafe extern "C" fn fcitx5_vnchkey_set_method(ctx: *mut Fcitx5VnchkeyContext, method: u32) {
    if !ctx.is_null() {
        (*ctx).engine.set_method(method_from_u32(method));
    }
}

/// Returns active input method (0 = Auto, 1 = Telex, 2 = VNI, 3 = SimpleTelex).
#[no_mangle]
pub unsafe extern "C" fn fcitx5_vnchkey_get_method(ctx: *mut Fcitx5VnchkeyContext) -> u32 {
    if !ctx.is_null() {
        method_to_u32((*ctx).engine.method())
    } else {
        0
    }
}

/// Configures Restore English (auto-restore).
#[no_mangle]
pub unsafe extern "C" fn fcitx5_vnchkey_set_auto_restore(ctx: *mut Fcitx5VnchkeyContext, enabled: bool) {
    if !ctx.is_null() {
        (*ctx).engine.set_auto_restore_english(enabled);
    }
}

/// Returns whether Restore English is enabled.
#[no_mangle]
pub unsafe extern "C" fn fcitx5_vnchkey_get_auto_restore(ctx: *mut Fcitx5VnchkeyContext) -> bool {
    if !ctx.is_null() {
        (*ctx).engine.auto_restore_english()
    } else {
        false
    }
}

/// Configures Chánh Tả spell checking.
#[no_mangle]
pub unsafe extern "C" fn fcitx5_vnchkey_set_spell_check(ctx: *mut Fcitx5VnchkeyContext, enabled: bool) {
    if !ctx.is_null() {
        (*ctx).engine.set_spell_check(enabled);
    }
}

/// Returns whether Chánh Tả spell checking is enabled.
#[no_mangle]
pub unsafe extern "C" fn fcitx5_vnchkey_get_spell_check(ctx: *mut Fcitx5VnchkeyContext) -> bool {
    if !ctx.is_null() {
        (*ctx).engine.spell_check()
    } else {
        false
    }
}

/// Configures User Dictionary of English & custom bypass words.
#[no_mangle]
pub unsafe extern "C" fn fcitx5_vnchkey_set_dictionary_enabled(ctx: *mut Fcitx5VnchkeyContext, enabled: bool) {
    if !ctx.is_null() {
        (*ctx).engine.set_enable_dictionary(enabled);
    }
}

/// Returns whether User Dictionary is enabled.
#[no_mangle]
pub unsafe extern "C" fn fcitx5_vnchkey_get_dictionary_enabled(ctx: *mut Fcitx5VnchkeyContext) -> bool {
    if !ctx.is_null() {
        (*ctx).engine.dictionary_enabled()
    } else {
        false
    }
}

/// Configures macro expansion.
#[no_mangle]
pub unsafe extern "C" fn fcitx5_vnchkey_set_macro_enabled(ctx: *mut Fcitx5VnchkeyContext, enabled: bool) {
    if !ctx.is_null() {
        (*ctx).engine.set_enable_macro(enabled);
    }
}

/// Returns whether macro expansion is enabled.
#[no_mangle]
pub unsafe extern "C" fn fcitx5_vnchkey_get_macro_enabled(ctx: *mut Fcitx5VnchkeyContext) -> bool {
    if !ctx.is_null() {
        (*ctx).engine.macro_enabled()
    } else {
        false
    }
}

/// Configures bracket transformation ([ -> ơ, ] -> ư).
#[no_mangle]
pub unsafe extern "C" fn fcitx5_vnchkey_set_bracket_transform(ctx: *mut Fcitx5VnchkeyContext, enabled: bool) {
    if !ctx.is_null() {
        (*ctx).engine.set_bracket_transform(enabled);
    }
}

/// Configures type w to produce ư rule (0 = NonStart, 1 = Always, 2 = Disabled).
#[no_mangle]
pub unsafe extern "C" fn fcitx5_vnchkey_set_w2u(ctx: *mut Fcitx5VnchkeyContext, mode: u32) {
    if !ctx.is_null() {
        let w2u = match mode {
            1 => vnchkey_core::W2UType::Always,
            2 => vnchkey_core::W2UType::Disabled,
            _ => vnchkey_core::W2UType::NonStart,
        };
        (*ctx).engine.set_type_w_to_u(w2u);
    }
}

/// Configures tone style (0 = Modern: oà, uý; 1 = Classic: hòa, ủy).
#[no_mangle]
pub unsafe extern "C" fn fcitx5_vnchkey_set_tone_style(ctx: *mut Fcitx5VnchkeyContext, style: u32) {
    if !ctx.is_null() {
        let tone_style = match style {
            1 => vnchkey_core::ToneStyle::Classic,
            _ => vnchkey_core::ToneStyle::Modern,
        };
        (*ctx).engine.set_tone_style(tone_style);
    }
}

/// Configures Backspace xóa cả âm tiết.
#[no_mangle]
pub unsafe extern "C" fn fcitx5_vnchkey_set_backspace_by_syllable(
    ctx: *mut Fcitx5VnchkeyContext,
    enabled: bool,
) {
    if !ctx.is_null() {
        (*ctx).engine.set_backspace_by_syllable(enabled);
    }
}

/// Configures Macro Preview inline.
#[no_mangle]
pub unsafe extern "C" fn fcitx5_vnchkey_set_macro_preview(
    ctx: *mut Fcitx5VnchkeyContext,
    enabled: bool,
) {
    if !ctx.is_null() {
        (*ctx).engine.set_macro_preview(enabled);
    }
}

/// Sets keystroke idle timeout in milliseconds (0 = disabled).
#[no_mangle]
pub unsafe extern "C" fn fcitx5_vnchkey_set_idle_timeout(ctx: *mut Fcitx5VnchkeyContext, ms: u64) {
    if !ctx.is_null() {
        (*ctx).engine.set_idle_timeout_ms(ms);
    }
}

/// Configures Quick Telex (cc->ch, gg->gi, kk->kh, nn->ng, pp->ph, qq->qu, tt->th).
#[no_mangle]
pub unsafe extern "C" fn fcitx5_vnchkey_set_quick_telex(ctx: *mut Fcitx5VnchkeyContext, enabled: bool) {
    if !ctx.is_null() {
        (*ctx).engine.set_quick_telex(enabled);
    }
}

/// Configures Quick Initial Consonants (f->ph, j->gi, w->qu).
#[no_mangle]
pub unsafe extern "C" fn fcitx5_vnchkey_set_quick_start_consonant(ctx: *mut Fcitx5VnchkeyContext, enabled: bool) {
    if !ctx.is_null() {
        (*ctx).engine.set_quick_start_consonant(enabled);
    }
}

/// Configures Quick Final Consonants (g->ng, h->nh, k->ch).
#[no_mangle]
pub unsafe extern "C" fn fcitx5_vnchkey_set_quick_end_consonant(ctx: *mut Fcitx5VnchkeyContext, enabled: bool) {
    if !ctx.is_null() {
        (*ctx).engine.set_quick_end_consonant(enabled);
    }
}

/// Returns keystroke idle timeout in milliseconds.
#[no_mangle]
pub unsafe extern "C" fn fcitx5_vnchkey_get_idle_timeout(ctx: *mut Fcitx5VnchkeyContext) -> u64 {
    if !ctx.is_null() {
        (*ctx).engine.idle_timeout_ms()
    } else {
        0
    }
}

/// Enables or disables on-device adaptive habit learning.
#[no_mangle]
pub unsafe extern "C" fn fcitx5_vnchkey_set_habit_learning_enabled(ctx: *mut Fcitx5VnchkeyContext, enabled: bool) {
    if !ctx.is_null() {
        (*ctx).engine.set_habit_learning_enabled(enabled);
    }
}

/// Returns whether on-device adaptive habit learning is enabled.
#[no_mangle]
pub unsafe extern "C" fn fcitx5_vnchkey_get_habit_learning_enabled(ctx: *mut Fcitx5VnchkeyContext) -> bool {
    if !ctx.is_null() {
        (*ctx).engine.habit_learning_enabled()
    } else {
        false
    }
}

/// Sets the number of corrections required before auto-promoting a word into the whitelist.
#[no_mangle]
pub unsafe extern "C" fn fcitx5_vnchkey_set_habit_promote_threshold(ctx: *mut Fcitx5VnchkeyContext, threshold: u32) {
    if !ctx.is_null() {
        (*ctx).engine.set_habit_promote_threshold(threshold);
    }
}

/// Returns the number of corrections required to auto-promote a word into the whitelist.
#[no_mangle]
pub unsafe extern "C" fn fcitx5_vnchkey_get_habit_promote_threshold(ctx: *mut Fcitx5VnchkeyContext) -> u32 {
    if !ctx.is_null() {
        (*ctx).engine.habit_promote_threshold()
    } else {
        0
    }
}

/// Unlearns a specific word so it can be typed with Vietnamese diacritics normally again.
#[no_mangle]
pub unsafe extern "C" fn fcitx5_vnchkey_unlearn_word(ctx: *mut Fcitx5VnchkeyContext, word: *const c_char) {
    if !ctx.is_null() && !word.is_null() {
        if let Ok(c_str) = CStr::from_ptr(word).to_str() {
            (*ctx).engine.unlearn_word(c_str);
        }
    }
}

/// Enables or disables Initial Case Anchor (ĐƯợc/ĐƯỢc -> Được, đƯỢc -> được).
#[no_mangle]
pub unsafe extern "C" fn fcitx5_vnchkey_set_initial_case_anchor(ctx: *mut Fcitx5VnchkeyContext, enabled: bool) {
    if !ctx.is_null() {
        (*ctx).engine.set_initial_case_anchor(enabled);
    }
}

/// Returns whether Initial Case Anchor is enabled.
#[no_mangle]
pub unsafe extern "C" fn fcitx5_vnchkey_get_initial_case_anchor(ctx: *mut Fcitx5VnchkeyContext) -> bool {
    if !ctx.is_null() {
        (*ctx).engine.initial_case_anchor()
    } else {
        false
    }
}

/// Returns tone style (0 = Modern: oà, uý; 1 = Classic: hòa, ủy).
#[no_mangle]
pub unsafe extern "C" fn fcitx5_vnchkey_get_tone_style(ctx: *mut Fcitx5VnchkeyContext) -> u32 {
    if !ctx.is_null() {
        match (*ctx).engine.tone_style() {
            vnchkey_core::ToneStyle::Modern => 0,
            vnchkey_core::ToneStyle::Classic => 1,
        }
    } else {
        0
    }
}

/// Searches for matching math symbols and emojis by shortcode prefix.
/// Results are formatted as lines of `symbol\t:shortcode:\n`.
/// Must be freed with `fcitx5_vnchkey_free_string`.
#[no_mangle]
pub unsafe extern "C" fn fcitx5_vnchkey_search_symbols(
    query: *const c_char,
    limit: u32,
) -> *mut c_char {
    if query.is_null() {
        return std::ptr::null_mut();
    }
    let c_str = match CStr::from_ptr(query).to_str() {
        Ok(s) => s,
        Err(_) => return std::ptr::null_mut(),
    };
    let matches = vnchkey_core::search_symbols(c_str, limit as usize);
    if matches.is_empty() {
        return std::ptr::null_mut();
    }
    let mut out = String::new();
    for (sym, code) in matches {
        out.push_str(sym);
        out.push('\t');
        out.push(':');
        out.push_str(code);
        out.push(':');
        out.push('\n');
    }
    match CString::new(out) {
        Ok(cs) => cs.into_raw(),
        Err(_) => std::ptr::null_mut(),
    }
}

/// Cycles the casing of the active composing word (lower -> UPPER -> Title Case -> lower).
/// Returns 1 if converted, and writes the required backspaces and replacement string to out_commit.
#[no_mangle]
pub unsafe extern "C" fn fcitx5_vnchkey_cycle_word_case(
    ctx: *mut Fcitx5VnchkeyContext,
    out_backspaces: *mut usize,
    out_commit: *mut *mut c_char,
) -> c_int {
    if !out_backspaces.is_null() {
        *out_backspaces = 0;
    }
    if !out_commit.is_null() {
        *out_commit = std::ptr::null_mut();
    }
    if ctx.is_null() {
        return 0;
    }
    let ctx = &mut *ctx;
    if let Some(output) = ctx.engine.cycle_current_word_case() {
        if !out_backspaces.is_null() {
            *out_backspaces = output.backspaces;
        }
        if !out_commit.is_null() {
            let c_str = CString::new(output.commit_text).unwrap_or_default();
            *out_commit = c_str.into_raw();
        }
        1
    } else {
        0
    }
}

/// Cycles the casing of arbitrary text or a selected string (e.g. from surrounding text).
/// Returns 1 on success and sets `out_cased`. Result must be freed with `fcitx5_vnchkey_free_string`.
#[no_mangle]
pub unsafe extern "C" fn fcitx5_vnchkey_cycle_text_case(
    text: *const c_char,
    out_cased: *mut *mut c_char,
) -> c_int {
    if !out_cased.is_null() {
        *out_cased = std::ptr::null_mut();
    }
    if text.is_null() || out_cased.is_null() {
        return 0;
    }
    if let Ok(c_str) = CStr::from_ptr(text).to_str() {
        let has_combining = c_str.chars().any(|c| ('\u{0300}'..='\u{036F}').contains(&c));
        let mut converted = vnchkey_core::cycle_text_casing(c_str);
        if has_combining {
            converted = vnchkey_core::engine::to_composite_unicode(&converted);
        }
        if let Ok(res_c) = CString::new(converted) {
            *out_cased = res_c.into_raw();
            return 1;
        }
    }
    0
}

/// Updates cached clipboard text for `$CLIPBOARD` macro expansion.
#[no_mangle]
pub unsafe extern "C" fn fcitx5_vnchkey_set_clipboard_text(
    ctx: *mut Fcitx5VnchkeyContext,
    text: *const c_char,
) {
    if ctx.is_null() || text.is_null() {
        return;
    }
    if let Ok(s) = CStr::from_ptr(text).to_str() {
        (*ctx).engine.set_clipboard_text(s);
    }
}

/// Enables or disables automatic sentence-start capitalization.
#[no_mangle]
pub unsafe extern "C" fn fcitx5_vnchkey_set_auto_capitalize(
    ctx: *mut Fcitx5VnchkeyContext,
    enabled: bool,
) {
    if !ctx.is_null() {
        (*ctx).engine.set_auto_capitalize(enabled);
    }
}

/// Enables or disables automatic space insertion after sentence-ending punctuation (`.`, `?`, `!`).
#[no_mangle]
pub unsafe extern "C" fn fcitx5_vnchkey_set_auto_space_after_punctuation(
    ctx: *mut Fcitx5VnchkeyContext,
    enabled: bool,
) {
    if !ctx.is_null() {
        (*ctx).engine.set_auto_space_after_punctuation(enabled);
    }
}

/// Returns whether automatic space insertion after punctuation is enabled.
#[no_mangle]
pub unsafe extern "C" fn fcitx5_vnchkey_get_auto_space_after_punctuation(
    ctx: *const Fcitx5VnchkeyContext,
) -> bool {
    if !ctx.is_null() {
        (*ctx).engine.auto_space_after_punctuation()
    } else {
        false
    }
}

/// Sets the user's personal Vietnamese dictionary (comma or newline separated words).
#[no_mangle]
pub unsafe extern "C" fn fcitx5_vnchkey_set_user_vietnamese_words(
    ctx: *mut Fcitx5VnchkeyContext,
    words_csv: *const c_char,
) {
    if ctx.is_null() || words_csv.is_null() {
        return;
    }
    if let Ok(s) = CStr::from_ptr(words_csv).to_str() {
        let words: Vec<String> = s
            .split(|c| c == ',' || c == '\n' || c == ';')
            .map(|w| w.trim().to_string())
            .filter(|w| !w.is_empty())
            .collect();
        (*ctx).engine.set_user_vietnamese_words(words);
    }
}

/// Enables or disables smart fuzzy vowel completion on Space.
#[no_mangle]
pub unsafe extern "C" fn fcitx5_vnchkey_set_smart_fuzzy_vowel(
    ctx: *mut Fcitx5VnchkeyContext,
    enabled: bool,
) {
    if !ctx.is_null() {
        (*ctx).engine.set_smart_fuzzy_vowel(enabled);
    }
}

/// Enables or disables ALL-CAPS acronym bypass protection.
#[no_mangle]
pub unsafe extern "C" fn fcitx5_vnchkey_set_acronym_bypass(
    ctx: *mut Fcitx5VnchkeyContext,
    enabled: bool,
) {
    if !ctx.is_null() {
        (*ctx).engine.set_acronym_bypass(enabled);
    }
}

/// Enables or disables Developer Mode (Markdown inline `` `...` `` & fenced ```` ```...``` ```` code bypass).
#[no_mangle]
pub unsafe extern "C" fn fcitx5_vnchkey_set_developer_mode(
    ctx: *mut Fcitx5VnchkeyContext,
    enabled: bool,
) {
    if !ctx.is_null() {
        (*ctx).engine.set_developer_mode(enabled);
    }
}

/// Returns whether Developer Mode is enabled.
#[no_mangle]
pub unsafe extern "C" fn fcitx5_vnchkey_get_developer_mode(
    ctx: *mut Fcitx5VnchkeyContext,
) -> bool {
    if !ctx.is_null() {
        (*ctx).engine.developer_mode()
    } else {
        true
    }
}

/// Configures whether typing Vietnamese inside Markdown backticks and fenced code blocks is allowed.
#[no_mangle]
pub unsafe extern "C" fn fcitx5_vnchkey_set_allow_vietnamese_in_backtick(
    ctx: *mut Fcitx5VnchkeyContext,
    enabled: bool,
) {
    if !ctx.is_null() {
        (*ctx).engine.set_allow_vietnamese_in_backtick(enabled);
    }
}

/// Enables or disables XKey-style debug logging with optional rotating file path (2 MB limit).
#[no_mangle]
pub unsafe extern "C" fn fcitx5_vnchkey_set_debug_logging(
    ctx: *mut Fcitx5VnchkeyContext,
    enabled: bool,
    log_path: *const c_char,
) {
    if ctx.is_null() {
        return;
    }
    if enabled {
        if !log_path.is_null() {
            if let Ok(path_str) = CStr::from_ptr(log_path).to_str() {
                if !path_str.is_empty() {
                    (*ctx).engine.attach_file_logger(path_str, 2 * 1024 * 1024);
                    return;
                }
            }
        }
        (*ctx).engine.set_debug_logging(true);
    } else {
        (*ctx).engine.detach_file_logger();
    }
}

/// Returns recent in-memory debug log lines joined by `\n` (free with `fcitx5_vnchkey_free_string`).
#[no_mangle]
pub unsafe extern "C" fn fcitx5_vnchkey_get_debug_logs(
    ctx: *mut Fcitx5VnchkeyContext,
) -> *mut c_char {
    if ctx.is_null() {
        return std::ptr::null_mut();
    }
    let joined = (*ctx).engine.recent_debug_logs().join("\n");
    match CString::new(joined) {
        Ok(c) => c.into_raw(),
        Err(_) => std::ptr::null_mut(),
    }
}

/// Returns whether typing Vietnamese inside Markdown backticks is allowed.
#[no_mangle]
pub unsafe extern "C" fn fcitx5_vnchkey_get_allow_vietnamese_in_backtick(
    ctx: *const Fcitx5VnchkeyContext,
) -> bool {
    if !ctx.is_null() {
        (*ctx).engine.allow_vietnamese_in_backtick()
    } else {
        false
    }
}

/// Enables or disables Sentence Momentum.
///
/// # Safety
/// `ctx` must be a valid pointer returned by `fcitx5_vnchkey_init` or null.
#[no_mangle]
pub unsafe extern "C" fn fcitx5_vnchkey_set_sentence_momentum(
    ctx: *mut Fcitx5VnchkeyContext,
    enabled: bool,
) {
    if !ctx.is_null() {
        (*ctx).engine.set_sentence_momentum(enabled);
    }
}

#[no_mangle]
pub unsafe extern "C" fn fcitx5_vnchkey_set_allow_foreign_consonants(
    ctx: *mut Fcitx5VnchkeyContext,
    enabled: bool,
) {
    if !ctx.is_null() {
        (*ctx).engine.set_allow_foreign_consonants(enabled);
    }
}

/// Returns whether Sentence Momentum is enabled.
///
/// # Safety
/// `ctx` must be a valid pointer returned by `fcitx5_vnchkey_init` or null.
#[no_mangle]
pub unsafe extern "C" fn fcitx5_vnchkey_get_sentence_momentum(
    ctx: *const Fcitx5VnchkeyContext,
) -> bool {
    if !ctx.is_null() {
        (*ctx).engine.sentence_momentum()
    } else {
        false
    }
}

/// Sets whether ambiguous EN/VN collision words prefer Vietnamese.
///
/// # Safety
/// `ctx` must be a valid pointer returned by `fcitx5_vnchkey_init` or null.
#[no_mangle]
pub unsafe extern "C" fn fcitx5_vnchkey_set_collision_prefers_vietnamese(
    ctx: *mut Fcitx5VnchkeyContext,
    enabled: bool,
) {
    if !ctx.is_null() {
        (*ctx).engine.set_collision_prefers_vietnamese(enabled);
    }
}

/// Returns whether ambiguous EN/VN collision words prefer Vietnamese.
///
/// # Safety
/// `ctx` must be a valid pointer returned by `fcitx5_vnchkey_init` or null.
#[no_mangle]
pub unsafe extern "C" fn fcitx5_vnchkey_get_collision_prefers_vietnamese(
    ctx: *const Fcitx5VnchkeyContext,
) -> bool {
    if !ctx.is_null() {
        (*ctx).engine.collision_prefers_vietnamese()
    } else {
        false
    }
}

/// Enables or disables frequency-based EN/VN disambiguation.
///
/// # Safety
/// `ctx` must be a valid pointer returned by `fcitx5_vnchkey_init` or null.
#[no_mangle]
pub unsafe extern "C" fn fcitx5_vnchkey_set_frequency_disambiguation(
    ctx: *mut Fcitx5VnchkeyContext,
    enabled: bool,
) {
    if !ctx.is_null() {
        (*ctx).engine.set_frequency_disambiguation(enabled);
    }
}

/// Returns whether frequency-based EN/VN disambiguation is enabled.
///
/// # Safety
/// `ctx` must be a valid pointer returned by `fcitx5_vnchkey_init` or null.
#[no_mangle]
pub unsafe extern "C" fn fcitx5_vnchkey_get_frequency_disambiguation(
    ctx: *const Fcitx5VnchkeyContext,
) -> bool {
    if !ctx.is_null() {
        (*ctx).engine.frequency_disambiguation()
    } else {
        false
    }
}

/// Enables or disables Math Context.
///
/// # Safety
/// `ctx` must be a valid pointer returned by `fcitx5_vnchkey_init` or null.
#[no_mangle]
pub unsafe extern "C" fn fcitx5_vnchkey_set_math_context(
    ctx: *mut Fcitx5VnchkeyContext,
    enabled: bool,
) {
    if !ctx.is_null() {
        (*ctx).engine.set_math_context(enabled);
    }
}

/// Returns whether Math Context is enabled.
///
/// # Safety
/// `ctx` must be a valid pointer returned by `fcitx5_vnchkey_init` or null.
#[no_mangle]
pub unsafe extern "C" fn fcitx5_vnchkey_get_math_context(
    ctx: *const Fcitx5VnchkeyContext,
) -> bool {
    if !ctx.is_null() {
        (*ctx).engine.math_context()
    } else {
        false
    }
}

/// Reads typing statistics from the engine.
#[no_mangle]
pub unsafe extern "C" fn fcitx5_vnchkey_get_stats(
    ctx: *const Fcitx5VnchkeyContext,
    words_typed: *mut u64,
    english_restored: *mut u64,
    macros_expanded: *mut u64,
    keystrokes_saved: *mut u64,
) {
    if ctx.is_null() {
        return;
    }
    let st = (*ctx).engine.stats();
    if !words_typed.is_null() {
        *words_typed = st.words_typed;
    }
    if !english_restored.is_null() {
        *english_restored = st.english_restored;
    }
    if !macros_expanded.is_null() {
        *macros_expanded = st.macros_expanded;
    }
    if !keystrokes_saved.is_null() {
        *keystrokes_saved = st.keystrokes_saved;
    }
}

/// Returns a live-inspector snapshot string (caller must free with `fcitx5_vnchkey_free_string`).
#[no_mangle]
pub unsafe extern "C" fn fcitx5_vnchkey_inspect_state(
    ctx: *const Fcitx5VnchkeyContext,
) -> *mut c_char {
    if ctx.is_null() {
        return std::ptr::null_mut();
    }
    let snapshot = (*ctx).engine.inspect_state();
    match CString::new(snapshot) {
        Ok(c_str) => c_str.into_raw(),
        Err(_) => std::ptr::null_mut(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::CStr;
    use std::ptr;

    unsafe fn take_ffi_string(ptr: *mut c_char) -> String {
        if ptr.is_null() {
            return String::new();
        }
        let s = CStr::from_ptr(ptr).to_string_lossy().into_owned();
        fcitx5_vnchkey_free_string(ptr);
        s
    }

    #[test]
    fn test_ffi_null_pointer_safety() {
        unsafe {
            // Every FFI entry point must gracefully handle null pointers without crashing or UB
            let mut bs: usize = 0;
            let mut commit: *mut c_char = ptr::null_mut();
            assert_eq!(fcitx5_vnchkey_process_key(ptr::null_mut(), 'a' as u32, 0.0, &mut bs, &mut commit), 0);
            fcitx5_vnchkey_reset(ptr::null_mut());
            fcitx5_vnchkey_set_charset(ptr::null_mut(), 1);
            fcitx5_vnchkey_handle_backspace(ptr::null_mut());
            assert!(fcitx5_vnchkey_get_current_word(ptr::null_mut()).is_null());
            assert!(fcitx5_vnchkey_get_completed_word(ptr::null_mut()).is_null());
            assert!(!fcitx5_vnchkey_has_active_word(ptr::null_mut()));
            assert_eq!(fcitx5_vnchkey_flip_word(ptr::null_mut(), &mut bs, &mut commit), 0);
            assert_eq!(fcitx5_vnchkey_undo_macro(ptr::null_mut(), &mut bs, &mut commit), 0);
            assert_eq!(fcitx5_vnchkey_undo_escape(ptr::null_mut(), &mut bs, &mut commit), 0);
            assert_eq!(fcitx5_vnchkey_rescue_sentence(ptr::null_mut(), ptr::null(), &mut commit), 0);
            assert_eq!(fcitx5_vnchkey_apply_accent_to_selection(ptr::null_mut(), ptr::null(), 's' as u32, &mut commit), 0);
            assert_eq!(fcitx5_vnchkey_cycle_word_case(ptr::null_mut(), &mut bs, &mut commit), 0);
            assert_eq!(fcitx5_vnchkey_cycle_text_case(ptr::null(), &mut commit), 0);
            fcitx5_vnchkey_free_string(ptr::null_mut());
            fcitx5_vnchkey_free(ptr::null_mut());
        }
    }

    #[test]
    fn test_ffi_full_lifecycle_and_memory_management() {
        unsafe {
            let ctx = fcitx5_vnchkey_init_with_method(1); // Telex
            assert!(!ctx.is_null());

            // Verify configuration getters & setters over C-ABI
            assert_eq!(fcitx5_vnchkey_get_method(ctx), 1);
            fcitx5_vnchkey_set_auto_restore(ctx, true);
            assert!(fcitx5_vnchkey_get_auto_restore(ctx));
            fcitx5_vnchkey_set_spell_check(ctx, true);
            assert!(fcitx5_vnchkey_get_spell_check(ctx));

            // Type "tieengs" -> "tiếng"
            let mut buffer = String::new();
            for (i, ch) in "tieengs".chars().enumerate() {
                let mut bs: usize = 0;
                let mut out_ptr: *mut c_char = ptr::null_mut();
                let consumed = fcitx5_vnchkey_process_key(ctx, ch as u32, (i * 20) as f64, &mut bs, &mut out_ptr);
                let commit = take_ffi_string(out_ptr);
                if consumed != 0 {
                    let keep = buffer.chars().count().saturating_sub(bs);
                    buffer = buffer.chars().take(keep).collect();
                    buffer.push_str(&commit);
                } else {
                    buffer.push(ch);
                }
            }
            assert_eq!(buffer, "tiếng");
            assert!(fcitx5_vnchkey_has_active_word(ctx));

            let current = take_ffi_string(fcitx5_vnchkey_get_current_word(ctx));
            assert_eq!(current, "tiếng");

            // Test Ngó Sen Word Rescue over FFI
            let raw_c = CString::new("chaof banj").unwrap();
            let mut rescued_ptr: *mut c_char = ptr::null_mut();
            let rescued_ok = fcitx5_vnchkey_rescue_sentence(ctx, raw_c.as_ptr(), &mut rescued_ptr);
            assert_eq!(rescued_ok, 1);
            assert_eq!(take_ffi_string(rescued_ptr), "chào bạn");

            // Test Selection Accent Rescue over FFI
            let sel_c = CString::new("tiêng").unwrap();
            let mut sel_out: *mut c_char = ptr::null_mut();
            let sel_ok = fcitx5_vnchkey_apply_accent_to_selection(ctx, sel_c.as_ptr(), 's' as u32, &mut sel_out);
            assert_eq!(sel_ok, 1);
            assert_eq!(take_ffi_string(sel_out), "tiếng");

            // Test Case Converter over FFI:
            // 1. Cycle active word case ("tiếng" -> "TIẾNG")
            let mut case_bs: usize = 0;
            let mut case_out: *mut c_char = ptr::null_mut();
            let case_ok = fcitx5_vnchkey_cycle_word_case(ctx, &mut case_bs, &mut case_out);
            assert_eq!(case_ok, 1);
            assert_eq!(take_ffi_string(case_out), "TIẾNG");

            // 2. Cycle arbitrary / selection text case ("việt nam" -> "VIỆT NAM")
            let phrase_c = CString::new("việt nam").unwrap();
            let mut text_cased_ptr: *mut c_char = ptr::null_mut();
            let text_ok = fcitx5_vnchkey_cycle_text_case(phrase_c.as_ptr(), &mut text_cased_ptr);
            assert_eq!(text_ok, 1);
            assert_eq!(take_ffi_string(text_cased_ptr), "VIỆT NAM");

            fcitx5_vnchkey_free(ctx);
        }
    }

    #[test]
    fn test_ffi_rapid_focus_switch_stress() {
        unsafe {
            let ctx = fcitx5_vnchkey_init();
            // Simulate 5,000 rapid window focus switches (Alt+Tab between Terminal Direct and Browser Preedit)
            for i in 0..5_000 {
                let mut bs: usize = 0;
                let mut out_ptr: *mut c_char = ptr::null_mut();
                fcitx5_vnchkey_process_key(ctx, 'v' as u32, i as f64, &mut bs, &mut out_ptr);
                fcitx5_vnchkey_free_string(out_ptr);

                let mut out_ptr2: *mut c_char = ptr::null_mut();
                fcitx5_vnchkey_process_key(ctx, 'i' as u32, (i + 1) as f64, &mut bs, &mut out_ptr2);
                fcitx5_vnchkey_free_string(out_ptr2);

                // Immediate focus switch reset mid-syllable
                fcitx5_vnchkey_reset(ctx);
                assert!(!fcitx5_vnchkey_has_active_word(ctx));
            }
            fcitx5_vnchkey_free(ctx);
        }
    }
}

/// Edits an existing word around the caret using SurroundingText (`before_caret`, `after_caret`).
/// Returns `true` if a Vietnamese transformation occurred, `false` otherwise.
#[no_mangle]
pub unsafe extern "C" fn fcitx5_vnchkey_edit_at_surrounding_text(
    ctx: *mut Fcitx5VnchkeyContext,
    before_caret: *const c_char,
    after_caret: *const c_char,
    ch: u32,
    out_backspaces: *mut usize,
    out_forward_deletes: *mut usize,
    out_commit: *mut *mut c_char,
) -> bool {
    if !out_backspaces.is_null() {
        *out_backspaces = 0;
    }
    if !out_forward_deletes.is_null() {
        *out_forward_deletes = 0;
    }
    if !out_commit.is_null() {
        *out_commit = std::ptr::null_mut();
    }
    if ctx.is_null() || before_caret.is_null() {
        return false;
    }
    let Some(c) = char::from_u32(ch) else {
        return false;
    };
    let before = CStr::from_ptr(before_caret).to_string_lossy();
    let after = if after_caret.is_null() {
        std::borrow::Cow::Borrowed("")
    } else {
        CStr::from_ptr(after_caret).to_string_lossy()
    };
    let ctx = &mut *ctx;
    if let Some(edit) = ctx.engine.edit_at_surrounding_text(&before, &after, c) {
        if !out_backspaces.is_null() {
            *out_backspaces = edit.backspaces;
        }
        if !out_forward_deletes.is_null() {
            *out_forward_deletes = edit.forward_deletes;
        }
        if !out_commit.is_null() {
            let c_str = CString::new(edit.commit_text).unwrap_or_default();
            *out_commit = c_str.into_raw();
        }
        true
    } else {
        false
    }
}

/// Exports the recent keystroke timeline (up to 32 chars) as a Rust unit test string.
/// Caller must free the returned pointer with `fcitx5_vnchkey_free_string`.
#[no_mangle]
pub unsafe extern "C" fn fcitx5_vnchkey_export_test_case(ctx: *mut Fcitx5VnchkeyContext) -> *mut c_char {
    if ctx.is_null() {
        return std::ptr::null_mut();
    }
    let ctx = &*ctx;
    let code = ctx.engine.export_rust_test_case();
    CString::new(code).unwrap_or_default().into_raw()
}

