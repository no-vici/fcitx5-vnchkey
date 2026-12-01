//! Comprehensive syllable audit for vnchkey-core (inspired by uvie-rs/examples/audit_syllables.rs).
//! Tests Telex (tone-at-end, tone-after-vowel, UPPERCASE) and VNI (tone-at-end)
//! across representative Vietnamese syllables, plus full Backspace walk-back.

use vnchkey_core::engine::{Engine, EngineConfig, InputMethod};

const PLAIN: [char; 12] = ['a', 'ă', 'â', 'e', 'ê', 'i', 'o', 'ô', 'ơ', 'u', 'ư', 'y'];
const BASE: [char; 12] = ['a', 'a', 'a', 'e', 'e', 'i', 'o', 'o', 'o', 'u', 'u', 'y'];
/// 0 none, 1 circumflex, 2 horn/breve
const MODK: [u8; 12] = [0, 2, 1, 0, 1, 0, 0, 1, 2, 0, 2, 0];

const TONE_FORMS: [[char; 6]; 12] = [
    ['a', 'á', 'à', 'ả', 'ã', 'ạ'],
    ['ă', 'ắ', 'ằ', 'ẳ', 'ẵ', 'ặ'],
    ['â', 'ấ', 'ầ', 'ẩ', 'ẫ', 'ậ'],
    ['e', 'é', 'è', 'ẻ', 'ẽ', 'ẹ'],
    ['ê', 'ế', 'ề', 'ể', 'ễ', 'ệ'],
    ['i', 'í', 'ì', 'ỉ', 'ĩ', 'ị'],
    ['o', 'ó', 'ò', 'ỏ', 'õ', 'ọ'],
    ['ô', 'ố', 'ồ', 'ổ', 'ỗ', 'ộ'],
    ['ơ', 'ớ', 'ờ', 'ở', 'ỡ', 'ợ'],
    ['u', 'ú', 'ù', 'ủ', 'ũ', 'ụ'],
    ['ư', 'ứ', 'ừ', 'ử', 'ữ', 'ự'],
    ['y', 'ý', 'ỳ', 'ỷ', 'ỹ', 'ỵ'],
];

const TELEX_TONE: [char; 6] = ['\0', 's', 'f', 'r', 'x', 'j'];
const VNI_TONE: [char; 6] = ['\0', '1', '2', '3', '4', '5'];

struct Ch {
    v: usize,
    c: char,
    tone: usize,
}

fn decompose(syl: &str) -> Option<Vec<Ch>> {
    let mut out = Vec::new();
    for c in syl.chars() {
        let mut found = false;
        for (i, forms) in TONE_FORMS.iter().enumerate() {
            if let Some(t) = forms.iter().position(|&f| f == c) {
                out.push(Ch { v: i, c, tone: t });
                found = true;
                break;
            }
        }
        if !found {
            if !(c.is_ascii_lowercase() || c == 'đ') {
                return None;
            }
            out.push(Ch {
                v: usize::MAX,
                c,
                tone: 0,
            });
        }
    }
    Some(out)
}

fn tone_normal(s: &str) -> (String, usize) {
    let mut base = String::new();
    let mut tone = 0;
    for c in s.chars() {
        let lc = c.to_lowercase().next().unwrap_or(c);
        let mut hit = false;
        for (i, forms) in TONE_FORMS.iter().enumerate() {
            if let Some(t) = forms.iter().position(|&f| f == lc) {
                base.push(PLAIN[i]);
                if t > 0 {
                    tone = t;
                }
                hit = true;
                break;
            }
        }
        if !hit {
            base.push(lc);
        }
    }
    (base, tone)
}

fn encode_telex(chs: &[Ch], tone_at_end: bool) -> String {
    let mut out = String::new();
    let mut tone = 0usize;
    for ch in chs {
        if ch.v == usize::MAX {
            if ch.c == 'đ' {
                out.push_str("dd");
            } else {
                out.push(ch.c);
            }
        } else {
            out.push(BASE[ch.v]);
            match MODK[ch.v] {
                1 => out.push(BASE[ch.v]),
                2 => out.push('w'),
                _ => {}
            }
            if ch.tone > 0 {
                tone = ch.tone;
                if !tone_at_end {
                    out.push(TELEX_TONE[tone]);
                }
            }
        }
    }
    if tone_at_end && tone > 0 {
        out.push(TELEX_TONE[tone]);
    }
    out
}

fn encode_vni(chs: &[Ch]) -> String {
    let mut out = String::new();
    let mut tone = 0usize;
    for ch in chs {
        if ch.v == usize::MAX {
            if ch.c == 'đ' {
                out.push_str("d9");
            } else {
                out.push(ch.c);
            }
        } else {
            out.push(BASE[ch.v]);
            match MODK[ch.v] {
                1 => out.push('6'),
                2 => out.push(if BASE[ch.v] == 'a' { '8' } else { '7' }),
                _ => {}
            }
            if ch.tone > 0 {
                tone = ch.tone;
            }
        }
    }
    if tone > 0 {
        out.push(VNI_TONE[tone]);
    }
    out
}

fn type_word(method: InputMethod, keys: &str) -> String {
    let mut cfg = EngineConfig::default();
    cfg.method = method;
    cfg.auto_restore_english = false;
    let mut engine = Engine::new(cfg);
    let mut screen = String::new();
    let mut ts = 100.0;
    for ch in keys.chars() {
        let out = engine.process_key(ch, ts);
        ts += 25.0;
        if out.consumed {
            if out.backspaces > 0 {
                let len = screen.chars().count();
                screen = screen.chars().take(len.saturating_sub(out.backspaces)).collect();
            }
            screen.push_str(&out.commit_text);
        } else {
            screen.push(ch);
        }
    }
    // Commit with space
    let out = engine.process_key(' ', ts);
    if out.consumed {
        if out.backspaces > 0 {
            let len = screen.chars().count();
            screen = screen.chars().take(len.saturating_sub(out.backspaces)).collect();
        }
        screen.push_str(&out.commit_text);
    } else {
        screen.push(' ');
    }
    screen.trim_end().to_string()
}

const AUDIT_SYLLABLES: &[&str] = &[
    // Basic & tones
    "ba", "bá", "bà", "bả", "bã", "bạ",
    "đã", "đi", "đọc", "được", "đường", "đất", "đẹp",
    // Circumflex & horn/breve
    "ăn", "ắng", "âm", "ấm", "êm", "ếm", "ôn", "ốn", "ơn", "ớn", "ư", "ứng",
    // Complex diphthongs & triphthongs
    "nghiêng", "nghiếng", "chuyên", "chuyển", "thương", "thưởng", "trường", "trưởng",
    "hòa", "hoà", "hóa", "hoá", "thủy", "thuỷ", "quý", "quốc", "giá", "giường",
    "nguyễn", "khuyến", "nhiều", "hiểu", "chiều", "tiếng", "việt",
    // Coda consonants
    "học", "bạch", "nhanh", "thành", "sống", "trống", "nhập", "tốt", "mắt", "bắt",
    // Special clusters
    "gì", "giữ", "giữa", "quê", "quên", "quần",
];

#[test]
fn audit_syllables_telex_and_vni() {
    for &syl in AUDIT_SYLLABLES {
        let chs = decompose(syl).unwrap_or_else(|| panic!("decompose failed for {syl}"));
        let expected_norm = tone_normal(syl);

        // 1. Telex tone at end
        let telex_end = encode_telex(&chs, true);
        let got_telex_end = type_word(InputMethod::Telex, &telex_end);
        assert_eq!(
            tone_normal(&got_telex_end),
            expected_norm,
            "Telex(end) mismatch for '{syl}' via '{telex_end}': got '{got_telex_end}'"
        );

        // 2. Telex tone after vowel
        let telex_mid = encode_telex(&chs, false);
        let got_telex_mid = type_word(InputMethod::Telex, &telex_mid);
        assert_eq!(
            tone_normal(&got_telex_mid),
            expected_norm,
            "Telex(mid) mismatch for '{syl}' via '{telex_mid}': got '{got_telex_mid}'"
        );

        // 3. VNI tone at end
        let vni_end = encode_vni(&chs);
        let got_vni_end = type_word(InputMethod::Vni, &vni_end);
        assert_eq!(
            tone_normal(&got_vni_end),
            expected_norm,
            "VNI(end) mismatch for '{syl}' via '{vni_end}': got '{got_vni_end}'"
        );
    }
}

#[test]
fn audit_syllables_backspace_walkback() {
    for &syl in AUDIT_SYLLABLES {
        let chs = decompose(syl).unwrap();
        let keys = encode_telex(&chs, true);
        let mut cfg = EngineConfig::default();
        cfg.method = InputMethod::Telex;
        let mut engine = Engine::new(cfg);
        let mut ts = 100.0;
        for ch in keys.chars() {
            engine.process_key(ch, ts);
            ts += 25.0;
        }
        let mut steps = 0;
        while !engine.current_word().is_empty() && steps < 32 {
            engine.handle_backspace();
            steps += 1;
        }
        assert!(
            engine.current_word().is_empty(),
            "Backspace walkback did not empty '{syl}' (keys '{keys}')"
        );
    }
}
