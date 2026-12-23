//! Context-aware bilingual collision disambiguation (Tier 1 & Tier 2 Bigram + Slang + Sentence-Start).
//!
//! Resolves English/Vietnamese Telex & Auto collisions using:
//! - Sentence-start capitalization (`Her`, `Is`, `Of`, `How`, `Now`, `See`, `Yes`, `Our`, ...)
//! - Preceding-word bigram context (`prev_word` stored on stack without heap allocation)
//! - Vietnamese slang & Southern/teencode extensions (`hẻ`, `zô`, `fả`, `fê`, `uả`, `ùi`, ...)

/// Outcome of context-aware collision resolution.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CollisionDecision {
    /// Keep/transform as Vietnamese.
    Vietnamese,
    /// Restore/keep as raw English.
    English,
    /// Not in the collision tables; fall back to standard engine rules.
    Neutral,
}

/// Fixed-capacity stack buffer storing the lowercase previous committed word (up to 32 UTF-8 bytes).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CollisionContext {
    prev_buf: [u8; 32],
    prev_len: usize,
    at_sentence_start: bool,
}

impl Default for CollisionContext {
    fn default() -> Self {
        Self::new()
    }
}

impl CollisionContext {
    /// Creates a fresh context at the start of a sentence.
    #[inline]
    pub const fn new() -> Self {
        Self {
            prev_buf: [0u8; 32],
            prev_len: 0,
            at_sentence_start: true,
        }
    }

    /// Returns a zero-cost stack snapshot of the current context before committing a word.
    #[inline]
    pub const fn snapshot(&self) -> Self {
        *self
    }

    /// Restores a previously saved context snapshot (used on 2-step Backspace undo).
    #[inline]
    pub fn restore(&mut self, prev: Self) {
        *self = prev;
    }

    /// Resets context on sentence boundary (`. ! ? \n`), navigation keys, or focus loss.
    #[inline]
    pub fn reset_sentence(&mut self) {
        self.prev_len = 0;
        self.at_sentence_start = true;
    }

    /// Updates context after a word is committed at a delimiter.
    pub fn commit_word(&mut self, committed: &str, ended_with_sentence_punct: bool) {
        if ended_with_sentence_punct {
            self.reset_sentence();
            return;
        }
        let trimmed = committed.trim();
        if trimmed.is_empty() {
            return;
        }
        let mut len = 0usize;
        for ch in trimmed.chars() {
            for lc in ch.to_lowercase() {
                let mut tmp = [0u8; 4];
                let encoded = lc.encode_utf8(&mut tmp).as_bytes();
                if len + encoded.len() > self.prev_buf.len() {
                    self.prev_len = 0;
                    self.at_sentence_start = false;
                    return;
                }
                self.prev_buf[len..len + encoded.len()].copy_from_slice(encoded);
                len += encoded.len();
            }
        }
        self.prev_len = len;
        self.at_sentence_start = false;
    }

    #[inline]
    fn prev_word(&self) -> &str {
        core::str::from_utf8(&self.prev_buf[..self.prev_len]).unwrap_or("")
    }
}

/// Evaluates a colliding token (`raw_en`) against `ctx` with zero heap allocations.
pub fn resolve_collision(
    raw_en: &str,
    ctx: &CollisionContext,
    allow_foreign_consonants: bool,
) -> CollisionDecision {
    let trimmed = raw_en.trim();
    let len = trimmed.len();
    if !(2..=16).contains(&len) || !trimmed.is_ascii() {
        return CollisionDecision::Neutral;
    }

    let mut lower_buf = [0u8; 16];
    let mut is_capitalized = false;
    let mut all_upper = true;
    for (i, &b) in trimmed.as_bytes().iter().enumerate() {
        if i == 0 && b.is_ascii_uppercase() {
            is_capitalized = true;
        }
        if !b.is_ascii_uppercase() {
            all_upper = false;
        }
        lower_buf[i] = b.to_ascii_lowercase();
    }
    let word = core::str::from_utf8(&lower_buf[..len]).unwrap_or("");

    // 1. Sentence-start capitalization (`Her`, `Is`, `Of`, `How`, `Now`, `See`, `Yes`, `Our`, ...)
    // Note: Excludes `As` (Tier-1 `Á`) and `Too` (`Tô`) to protect Vietnamese sentence starters.
    // Ignores ALL-CAPS words so acronyms/headers follow acronym rules.
    if is_capitalized
        && !all_upper
        && ctx.at_sentence_start
        && matches!(
            word,
            "is" | "if" | "or" | "of" | "her" | "how" | "now" | "see" | "yes" | "our"
        )
    {
        return CollisionDecision::English;
    }

    let prev = ctx.prev_word();
    let prev_has_vi_diacritics = has_vietnamese_diacritics(prev);
    let prev_looks_english = !prev.is_empty() && !prev_has_vi_diacritics && looks_like_english(prev);

    // 2. Tier-1 (Vietnamese default, overridden to English by English markers/bigrams)
    if let Some(specific_en) = lookup_tier1_specific_en(word) {
        if prev_looks_english
            || is_in_sorted_slice(prev, PURE_EN_MARKERS)
            || is_in_sorted_slice(prev, specific_en)
        {
            return CollisionDecision::English;
        }
        return CollisionDecision::Vietnamese;
    }

    // 3. Tier-2 (English default, overridden to Vietnamese by specific bigrams or high-VN-frequency diacritic context)
    if let Some(specific_vi) = lookup_tier2_specific_vi(word, allow_foreign_consonants) {
        if is_in_sorted_slice(prev, specific_vi) {
            return CollisionDecision::Vietnamese;
        }
        if prev_has_vi_diacritics && is_high_vn_frequency_tier2(word) {
            return CollisionDecision::Vietnamese;
        }
        return CollisionDecision::English;
    }

    CollisionDecision::Neutral
}

/// Returns `true` if `word` is a Vietnamese slang/dialect token that should be accepted
/// as valid Vietnamese when produced by Telex/Auto (`hẻ`, `zô`, `fả`, `fê`, `uả`, `ùi`, `fải`).
#[inline]
pub fn is_slang_vietnamese_syllable(word: &str) -> bool {
    matches!(
        word,
        "hẻ" | "Hẻ"
            | "zô"
            | "Zô"
            | "fải"
            | "Fải"
            | "fả"
            | "Fả"
            | "fê"
            | "Fê"
            | "ùi"
            | "Ùi"
            | "uả"
            | "Uả"
    )
}

#[inline]
fn is_high_vn_frequency_tier2(word: &str) -> bool {
    crate::english_frequency::scores(word)
        .map(|(en, vn)| vn >= 120 && en <= vn.saturating_add(40))
        .unwrap_or(false)
}

const PURE_EN_MARKERS: &[&str] = &[
    "about", "above", "after", "already", "although", "always", "and", "another", "any", "are",
    "as", "away", "back", "because", "been", "before", "being", "below", "between", "but", "can",
    "could", "did", "does", "down", "during", "each", "even", "every", "extremely", "fairly",
    "for", "from", "had", "have", "her", "here", "his", "if", "into", "is", "its", "just", "left",
    "may", "might", "must", "my", "never", "nor", "of", "off", "often", "only", "onto", "our",
    "out", "over", "pretty", "quite", "rather", "really", "right", "shall", "should", "since",
    "some", "sometimes", "still", "such", "that", "the", "their", "there", "these", "this",
    "those", "though", "through", "under", "unless", "until", "up", "upon", "usually", "very",
    "was", "were", "what", "when", "where", "whether", "which", "while", "who", "whom", "whose",
    "why", "will", "with", "within", "without", "would", "yet", "your",
];

fn lookup_tier1_specific_en(word: &str) -> Option<&'static [&'static str]> {
    match word {
        "as" => Some(&["far", "long", "much", "soon", "well"]),
        "bar" => Some(&[
            "a", "at", "bottom", "foo", "gold", "in", "menu", "nav", "open", "progress",
            "scroll", "search", "side", "snack", "status", "task", "to", "tool", "top",
        ]),
        "bee" => Some(&["a", "bumble", "busy", "honey", "queen", "spelling", "worker"]),
        "boo" => Some(&["a", "peek", "say"]),
        "bow" => Some(&["a", "cross", "hair", "long", "rain", "ribbon", "take"]),
        "bus" => Some(&[
            "a", "address", "by", "can", "catch", "city", "data", "miss", "on", "pci", "school",
            "shuttle", "take", "usb",
        ]),
        "car" => Some(&[
            "a", "black", "blue", "by", "drive", "electric", "fast", "new", "old", "park",
            "police", "red", "rent", "sports", "white",
        ]),
        "char" => Some(&[
            "a", "array", "ascii", "const", "in", "let", "mut", "null", "of", "pointer", "type",
            "unsigned", "utf8",
        ]),
        "chef" => Some(&[
            "a", "executive", "french", "good", "great", "head", "italian", "master", "pastry",
            "personal", "private", "sous",
        ]),
        "coo" => Some(&["a", "bill"]),
        "cow" => Some(&[
            "a", "black", "brown", "cash", "dairy", "holy", "mad", "milk", "white",
        ]),
        "has" => Some(&["everyone", "he", "it", "nobody", "she", "someone"]),
        "how" => Some(&[
            "ask", "explain", "know", "learn", "no", "see", "show", "tell", "understand", "wonder",
        ]),
        "lee" => Some(&["ang", "bruce", "dr", "harper", "mr", "ms", "robert", "spike", "stan"]),
        "low" => Some(&[
            "a", "all-time", "buy", "extra", "feel", "get", "go", "high", "record", "run", "so",
            "super", "too", "ultra",
        ]),
        "mix" => Some(&[
            "a", "audio", "best", "cake", "dj", "good", "great", "in", "music", "nice", "perfect",
            "sound", "strange", "to", "track", "weird",
        ]),
        "moo" => Some(&["a", "go", "say"]),
        "now" => Some(&[
            "act", "available", "buy", "do", "download", "go", "live", "open", "start", "till",
            "try",
        ]),
        "our" => Some(&["in", "of", "on", "to"]),
        "row" => Some(&[
            "a", "add", "column", "delete", "first", "front", "get", "in", "last", "new", "next",
            "per", "second", "select", "single", "table", "third",
        ]),
        "rust" => Some(&[
            "a", "cargo", "code", "compiler", "in", "is", "learn", "programming", "use", "using",
            "with", "write",
        ]),
        "sir" => Some(&[
            "dear", "excuse", "good", "hello", "hi", "mr", "no", "thank", "thanks", "yes",
        ]),
        "six" => Some(&[
            "at", "chapter", "divided", "in", "level", "minus", "number", "page", "part", "plus",
            "stage", "step", "times", "top",
        ]),
        "sow" => Some(&["a", "farmers", "they", "to", "we", "you"]),
        "tax" => Some(&[
            "corporate", "file", "free", "high", "income", "low", "no", "pay", "property", "rate",
            "return", "sales", "vat",
        ]),
        "tee" => Some(&[
            "a", "black", "cotton", "crew", "golf", "graphic", "plain", "v-neck", "white",
        ]),
        "too" => Some(&[
            "bad", "big", "cold", "early", "easy", "far", "fast", "few", "good", "hard", "him",
            "hot", "late", "little", "long", "many", "me", "much", "short", "slow", "small",
            "soon", "them", "us", "way", "you",
        ]),
        "tour" => Some(&["a", "city", "europe", "food", "guided", "on", "world"]),
        "tow" => Some(&["a", "boat", "hook", "in", "on", "rope", "truck"]),
        "tree" => Some(&[
            "a", "apple", "ast", "avl", "b", "big", "binary", "decision", "dom", "family", "green",
            "oak", "parse", "pine", "red-black", "syntax", "tall",
        ]),
        "vow" => Some(&[
            "a", "break", "keep", "make", "marriage", "solemn", "take", "wedding",
        ]),
        "zoo" => Some(&["a", "at", "city", "in", "local", "petting", "to"]),
        _ => None,
    }
}

fn lookup_tier2_specific_vi(
    word: &str,
    allow_foreign_consonants: bool,
) -> Option<&'static [&'static str]> {
    match word {
        "ax" => Some(&["ã"]),
        "box" => Some(&["bõ", "chả", "chẳng", "có", "không", "đâu"]),
        "ex" => Some(&["lẽo", "nhẽo", "ẽ", "ẽo"]),
        "far" if allow_foreign_consonants => Some(&["dối", "fả", "giả", "làm", "đồ"]),
        "fee" if allow_foreign_consonants => Some(&["cực", "fê", "phê", "quá", "rất", "đã"]),
        "gas" => Some(&["bạc", "ghép", "gá", "nghĩa", "tạm", "đặt", "ở"]),
        "goo" => Some(&["cổ", "ghề", "gô", "mặt", "đầu"]),
        "her" => Some(&["chè", "hẻ", "khe", "sứt"]),
        "hose" => Some(&["hé", "hóe", "lóe", "nhóe"]),
        "if" => Some(&["bì", "kì", "lì", "mì", "sì", "tì", "ì"]),
        "is" => Some(&["nhí", "thí", "tí", "í"]),
        "nor" => Some(&[
            "bắn", "chiếc", "cung", "cái", "cây", "khô", "mỏ", "mồm", "nỏ", "tên",
        ]),
        "of" => Some(&["bò", "cò", "gò", "lò", "mò", "thò", "tò", "ò"]),
        "or" => Some(&["bỏ", "mỏ", "ngỏ", "nhỏ", "thỏ", "đỏ", "ỏ", "ỏn"]),
        "ox" => Some(&["lõng", "mõng", "õ", "õng"]),
        "pose" => Some(&["còi", "kêu", "póe"]),
        "rose" => Some(&["hét", "kêu", "la", "róe"]),
        "see" => Some(&["con", "dịch", "sê", "xê"]),
        "us" => Some(&["béo", "cú", "mú", "mập", "tròn", "tú", "vú", "ú"]),
        "war" => Some(&["gì", "sao", "trời", "uả", "ủa"]),
        "yes" => Some(&["yé"]),
        _ => None,
    }
}

#[inline]
fn is_in_sorted_slice(target: &str, slice: &[&str]) -> bool {
    !target.is_empty() && slice.binary_search(&target).is_ok()
}

#[inline]
fn has_vietnamese_diacritics(s: &str) -> bool {
    !s.is_ascii()
}

#[inline]
fn looks_like_english(s: &str) -> bool {
    if s.as_bytes()
        .iter()
        .any(|&b| matches!(b, b'f' | b'j' | b'w' | b'z'))
    {
        return true;
    }
    s.ends_with("ing")
        || s.ends_with("tion")
        || s.ends_with("ed")
        || s.ends_with("ly")
        || s.ends_with("ment")
        || s.ends_with("ness")
        || s.ends_with("able")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn simulate_sequence(tokens: &[(&str, bool)]) -> Vec<CollisionDecision> {
        let mut ctx = CollisionContext::new();
        let mut results = Vec::with_capacity(tokens.len());

        for &(raw_en, ended_with_punct) in tokens {
            let decision = resolve_collision(raw_en, &ctx, true);
            results.push(decision);

            let committed = match decision {
                CollisionDecision::Vietnamese => mock_telex_to_vi(raw_en),
                CollisionDecision::English | CollisionDecision::Neutral => raw_en.to_string(),
            };
            ctx.commit_word(&committed, ended_with_punct);
        }

        results
    }

    fn mock_telex_to_vi(raw: &str) -> String {
        match raw.to_lowercase().as_str() {
            "car" => "cả",
            "coo" => "cô",
            "too" => "tô",
            "cow" => "cơ",
            "bow" => "bơ",
            "chef" => "chè",
            "six" => "sĩ",
            "her" => "hẻ",
            "of" => "ò",
            "is" => "í",
            "if" => "ì",
            "or" => "ỏ",
            "as" => "á",
            "us" => "ú",
            "ex" => "ẽ",
            "ox" => "õ",
            "now" => "nơ",
            "how" => "hơ",
            "see" => "sê",
            other => other,
        }
        .to_string()
    }

    #[test]
    fn test_sorted_tables_invariant() {
        assert!(
            PURE_EN_MARKERS.windows(2).all(|w| w[0] < w[1]),
            "PURE_EN_MARKERS is not sorted in strict UTF-8 byte order!"
        );

        let tier1_keys = [
            "as", "bar", "bee", "boo", "bow", "bus", "car", "chef", "coo", "cow", "has", "how",
            "lee", "low", "mix", "moo", "now", "our", "row", "sir", "six", "sow", "tax", "tee",
            "too", "tour", "tow", "tree", "vow", "zoo",
        ];
        for key in tier1_keys {
            let slice = lookup_tier1_specific_en(key).unwrap();
            assert!(
                slice.windows(2).all(|w| w[0] < w[1]),
                "Tier 1 slice unsorted for '{key}'"
            );
        }

        let tier2_keys = [
            "ax", "box", "ex", "far", "fee", "gas", "goo", "her", "hose", "if", "is", "nor", "of",
            "or", "ox", "pose", "rose", "see", "us", "war", "yes",
        ];
        for key in tier2_keys {
            let slice = lookup_tier2_specific_vi(key, true).unwrap();
            assert!(
                slice.windows(2).all(|w| w[0] < w[1]),
                "Tier 2 slice unsorted for '{key}'"
            );
        }
    }

    #[test]
    fn test_sentence_start_capitalization() {
        let ctx = CollisionContext::new();

        // English sentence starters
        assert_eq!(resolve_collision("Her", &ctx, true), CollisionDecision::English);
        assert_eq!(resolve_collision("Is", &ctx, true), CollisionDecision::English);
        assert_eq!(resolve_collision("If", &ctx, true), CollisionDecision::English);
        assert_eq!(resolve_collision("Or", &ctx, true), CollisionDecision::English);
        assert_eq!(resolve_collision("Now", &ctx, true), CollisionDecision::English);
        assert_eq!(resolve_collision("How", &ctx, true), CollisionDecision::English);

        // Vietnamese sentence starters ('Á', 'Tô', 'Cô', 'Cả', 'Cơ') stay Vietnamese
        assert_eq!(resolve_collision("As", &ctx, true), CollisionDecision::Vietnamese);
        assert_eq!(resolve_collision("Too", &ctx, true), CollisionDecision::Vietnamese);
        assert_eq!(resolve_collision("Coo", &ctx, true), CollisionDecision::Vietnamese);
        assert_eq!(resolve_collision("Car", &ctx, true), CollisionDecision::Vietnamese);
        assert_eq!(resolve_collision("Cow", &ctx, true), CollisionDecision::Vietnamese);

        // Mid-sentence capitalization does not trigger sentence-start rule
        let mut mid_ctx = CollisionContext::new();
        mid_ctx.commit_word("nhà", false);
        assert_eq!(resolve_collision("Car", &mid_ctx, true), CollisionDecision::Vietnamese);
    }

    #[test]
    fn test_bilingual_diacritics_guard_for_tier2() {
        // "Mình gửi her file" -> "gửi" has Vietnamese diacritics, but "her" ("hẻ") has low VN frequency
        // and "gửi" is not in Tier-2 specific VI triggers for "her", so "her" stays English.
        let mut ctx_gui = CollisionContext::new();
        ctx_gui.commit_word("gửi", false);
        assert_eq!(resolve_collision("her", &ctx_gui, true), CollisionDecision::English);

        // "chè her" -> "chè" IS in Tier-2 specific VI triggers for "her" -> "hẻ"
        let mut ctx_che = CollisionContext::new();
        ctx_che.commit_word("chè", false);
        assert_eq!(resolve_collision("her", &ctx_che, true), CollisionDecision::Vietnamese);
    }

    #[test]
    fn test_mixed_bilingual_stream_and_sentence_reset() {
        let stream = [
            ("Anh", false),
            ("car", false),
            ("nhà", false),
            ("tôi", false),
            ("ăn", false),
            ("chef", false),
            ("her", true),
            ("Her", false),
            ("car", false),
            ("is", false),
            ("too", false),
            ("low", true),
        ];

        let decisions = simulate_sequence(&stream);
        assert_eq!(
            decisions,
            vec![
                CollisionDecision::Neutral,
                CollisionDecision::Vietnamese,
                CollisionDecision::Neutral,
                CollisionDecision::Neutral,
                CollisionDecision::Neutral,
                CollisionDecision::Vietnamese,
                CollisionDecision::Vietnamese,
                CollisionDecision::English,
                CollisionDecision::English,
                CollisionDecision::English,
                CollisionDecision::English,
                CollisionDecision::English,
            ]
        );
    }
}
