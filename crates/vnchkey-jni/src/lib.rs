use jni::objects::{JClass, JObject, JObjectArray, JString};
use jni::sys::{jboolean, jdouble, jint, jlong, jstring, JNI_FALSE, JNI_TRUE};
use jni::JNIEnv;
use vnchkey_core::engine::{Charset, Engine, EngineConfig, InputMethod, ToneStyle};

#[no_mangle]
pub extern "system" fn Java_com_vnchflex_vietkeyboard_engine_NativeVnchKey_nativeCreate(
    _env: JNIEnv,
    _class: JClass,
) -> jlong {
    let config = EngineConfig {
        method: InputMethod::Telex,
        tone_style: ToneStyle::Classic,
        charset: Charset::Unicode,
        auto_restore_english: true,
        spell_check: true,
        enable_dictionary: true,
        ..EngineConfig::default()
    };
    Box::into_raw(Box::new(Engine::new(config))) as jlong
}

#[no_mangle]
pub unsafe extern "system" fn Java_com_vnchflex_vietkeyboard_engine_NativeVnchKey_nativeDestroy(
    _env: JNIEnv,
    _class: JClass,
    ptr: jlong,
) {
    if ptr != 0 {
        drop(Box::from_raw(ptr as *mut Engine));
    }
}

#[no_mangle]
pub unsafe extern "system" fn Java_com_vnchflex_vietkeyboard_engine_NativeVnchKey_nativeReset(
    _env: JNIEnv,
    _class: JClass,
    ptr: jlong,
) {
    if ptr != 0 {
        (&mut *(ptr as *mut Engine)).reset();
    }
}

#[no_mangle]
pub unsafe extern "system" fn Java_com_vnchflex_vietkeyboard_engine_NativeVnchKey_nativeSetOptions(
    _env: JNIEnv,
    _class: JClass,
    ptr: jlong,
    modern_orthography: jboolean,
    quick_telex: jboolean,
    quick_end_consonant: jboolean,
    auto_restore_english: jboolean,
) {
    if ptr == 0 {
        return;
    }
    let engine = &mut *(ptr as *mut Engine);
    engine.set_tone_style(if modern_orthography != JNI_FALSE {
        ToneStyle::Modern
    } else {
        ToneStyle::Classic
    });
    engine.set_quick_telex(quick_telex != JNI_FALSE);
    engine.set_quick_end_consonant(quick_end_consonant != JNI_FALSE);
    engine.set_auto_restore_english(auto_restore_english != JNI_FALSE);
}

#[no_mangle]
pub unsafe extern "system" fn Java_com_vnchflex_vietkeyboard_engine_NativeVnchKey_nativeSetTypeWToU(
    _env: JNIEnv,
    _class: JClass,
    ptr: jlong,
    mode: jni::sys::jint,
) {
    if ptr == 0 {
        return;
    }
    let engine = &mut *(ptr as *mut Engine);
    let w2u = match mode {
        1 => vnchkey_core::W2UType::Always,
        2 => vnchkey_core::W2UType::Disabled,
        _ => vnchkey_core::W2UType::NonStart,
    };
    engine.set_type_w_to_u(w2u);
}

#[no_mangle]
pub unsafe extern "system" fn Java_com_vnchflex_vietkeyboard_engine_NativeVnchKey_nativeSetDeveloperMode(
    _env: JNIEnv,
    _class: JClass,
    ptr: jlong,
    enabled: jboolean,
) {
    if ptr == 0 {
        return;
    }
    let engine = &mut *(ptr as *mut Engine);
    engine.set_developer_mode(enabled != JNI_FALSE);
}

#[no_mangle]
pub unsafe extern "system" fn Java_com_vnchflex_vietkeyboard_engine_NativeVnchKey_nativeSetWhitelist(
    mut env: JNIEnv,
    _class: JClass,
    ptr: jlong,
    words: JObjectArray,
) {
    if ptr == 0 || words.is_null() {
        return;
    }
    let engine = &mut *(ptr as *mut Engine);
    let len = env.get_array_length(&words).unwrap_or(0);
    let mut list = Vec::with_capacity(len.max(0) as usize);
    for i in 0..len {
        let _ = env.with_local_frame(8, |env| {
            if let Ok(obj) = env.get_object_array_element(&words, i) {
                let jstr = JString::from(obj);
                if let Ok(s) = env.get_string(&jstr) {
                    list.push(s.to_string_lossy().into_owned());
                };
            }
            Ok::<(), jni::errors::Error>(())
        });
    }
    engine.set_user_vietnamese_words(list);
}

/// Trả về `IntArray` dài 3 phần tử: `[consumed (0/1), backspaces, auto_restored (0/1)]`
/// và ghi chuỗi `commit_text` vào phần tử 0 của `outCommitHolder: Array<String?>`.
#[no_mangle]
pub unsafe extern "system" fn Java_com_vnchflex_vietkeyboard_engine_NativeVnchKey_nativeProcessKey(
    env: JNIEnv,
    _class: JClass,
    ptr: jlong,
    code_point: jint,
    timestamp_ms: jdouble,
    out_commit_holder: JObjectArray,
) -> jni::sys::jintArray {
    let meta = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut m = [0i32; 3];
        if ptr != 0 {
            if let Some(ch) = char::from_u32(code_point as u32) {
                let engine = &mut *(ptr as *mut Engine);
                let out = engine.process_key(ch, timestamp_ms);
                m[0] = if out.consumed { 1 } else { 0 };
                m[1] = out.backspaces as i32;
                m[2] = if out.auto_restored { 1 } else { 0 };

                if !out_commit_holder.is_null() {
                    if let Ok(j_commit) = env.new_string(&out.commit_text) {
                        let _ = env.set_object_array_element(&out_commit_holder, 0, JObject::from(j_commit));
                    }
                }
            }
        }
        m
    }))
    .unwrap_or([0, 0, 0]);
    match env.new_int_array(3) {
        Ok(arr) => {
            let _ = env.set_int_array_region(&arr, 0, &meta);
            arr.into_raw()
        }
        Err(_) => std::ptr::null_mut(),
    }
}

#[no_mangle]
pub unsafe extern "system" fn Java_com_vnchflex_vietkeyboard_engine_NativeVnchKey_nativeHandleBackspace(
    _env: JNIEnv,
    _class: JClass,
    ptr: jlong,
) -> jboolean {
    if ptr == 0 {
        return JNI_FALSE;
    }
    if (&mut *(ptr as *mut Engine)).handle_backspace() {
        JNI_TRUE
    } else {
        JNI_FALSE
    }
}

#[no_mangle]
pub unsafe extern "system" fn Java_com_vnchflex_vietkeyboard_engine_NativeVnchKey_nativeGetCurrentWord(
    env: JNIEnv,
    _class: JClass,
    ptr: jlong,
) -> jstring {
    if ptr == 0 {
        return std::ptr::null_mut();
    }
    let word = (&*(ptr as *mut Engine)).current_word();
    env.new_string(word)
        .map(|s| s.into_raw())
        .unwrap_or(std::ptr::null_mut())
}

#[no_mangle]
pub unsafe extern "system" fn Java_com_vnchflex_vietkeyboard_engine_NativeVnchKey_nativeReplayKeys(
    mut env: JNIEnv,
    _class: JClass,
    ptr: jlong,
    keys: JString,
) -> jstring {
    if ptr == 0 {
        return std::ptr::null_mut();
    }
    let engine = &mut *(ptr as *mut Engine);
    engine.reset();

    if !keys.is_null() {
        if let Ok(java_str) = env.get_string(&keys) {
            let raw = java_str.to_string_lossy();
            for ch in raw.chars() {
                engine.process_key(ch, 0.0);
            }
        }
    }

    let word = engine.current_word();
    env.new_string(word)
        .map(|s| s.into_raw())
        .unwrap_or(std::ptr::null_mut())
}

#[inline]
unsafe fn undo_macro_core(ptr: jlong) -> Option<(i32, String)> {
    if ptr == 0 {
        return None;
    }
    let engine = &mut *(ptr as *mut Engine);
    engine
        .undo_macro_expansion()
        .map(|(bs, commit)| (bs as i32, commit))
}

#[no_mangle]
pub unsafe extern "system" fn Java_com_vnchflex_vietkeyboard_engine_NativeVnchKey_nativeUndoMacro(
    env: JNIEnv,
    _class: JClass,
    ptr: jlong,
    out_commit_holder: jni::objects::JObjectArray,
) -> jni::sys::jintArray {
    let mut meta = [0i32; 2];
    if let Some((bs, commit)) = undo_macro_core(ptr) {
        meta[0] = 1;
        meta[1] = bs;
        if !out_commit_holder.is_null() {
            if let Ok(jstr) = env.new_string(&commit) {
                let _ = env.set_object_array_element(&out_commit_holder, 0, jstr);
            }
        }
    }
    match env.new_int_array(2) {
        Ok(arr) => {
            let _ = env.set_int_array_region(&arr, 0, &meta);
            arr.into_raw()
        }
        Err(_) => std::ptr::null_mut(),
    }
}

#[no_mangle]
pub unsafe extern "system" fn Java_com_vnchflex_vietkeyboard_engine_NativeVnchKey_nativeSetAllowForeignConsonants(
    _env: JNIEnv,
    _class: JClass,
    ptr: jlong,
    enabled: jni::sys::jboolean,
) {
    if ptr == 0 {
        return;
    }
    let engine = &mut *(ptr as *mut Engine);
    engine.set_allow_foreign_consonants(enabled != 0);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_jni_undo_macro_core_null_and_two_step_bigram() {
        unsafe {
            assert_eq!(undo_macro_core(0), None);

            let config = EngineConfig {
                method: InputMethod::Telex,
                tone_style: ToneStyle::Classic,
                charset: Charset::Unicode,
                auto_restore_english: true,
                spell_check: true,
                enable_dictionary: true,
                ..EngineConfig::default()
            };
            let ptr = Box::into_raw(Box::new(Engine::new(config))) as jlong;
            let engine = &mut *(ptr as *mut Engine);

            for ch in "a car ".chars() {
                engine.process_key(ch, 0.0);
            }

            assert_eq!(undo_macro_core(ptr), Some((1, String::new())));
            assert_eq!(undo_macro_core(ptr), Some((3, "cả".to_string())));
            assert_eq!(engine.current_word(), "cả");
            assert_eq!(undo_macro_core(ptr), None);

            drop(Box::from_raw(ptr as *mut Engine));
        }
    }
}
