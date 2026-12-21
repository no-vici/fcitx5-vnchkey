//! # vnchKey Core
//!
//! Memory-safe Vietnamese syllable transformation engine designed for Fcitx5 and Linux desktop.
//! Incorporates English auto-restore (Restore English), Chánh Tả validation, and smart casing.
//!
//! # Safety
//! All modules in this crate forbid unsafe code:
#![forbid(unsafe_code)]
#![warn(missing_docs, rust_2018_idioms)]

pub mod auto_restore;
pub mod casing;
pub mod collision;
pub mod engine;
pub mod english_frequency;
pub mod glyph;
pub mod habit_learner;
pub mod logger;
pub mod macros;
pub mod presets;
pub mod symbols;
pub mod syllable_parser;
pub mod telex;
pub mod vietnamese_dict;
pub mod vni;

/// Fixed-capacity stack-allocated char buffer (`[char; 64]`) for zero-allocation hot paths.
#[derive(Clone, Copy)]
pub(crate) struct StackChars {
    buf: [char; 64],
    len: usize,
}

impl StackChars {
    #[inline]
    pub fn from_str(s: &str) -> Self {
        let mut buf = ['\0'; 64];
        let mut len = 0;
        for c in s.chars() {
            if len < 64 {
                buf[len] = c;
                len += 1;
            } else {
                break;
            }
        }
        Self { buf, len }
    }

    #[inline]
    pub fn push(&mut self, c: char) {
        if self.len < 64 {
            self.buf[self.len] = c;
            self.len += 1;
        }
    }

    #[inline]
    pub fn pop(&mut self) -> Option<char> {
        if self.len == 0 {
            None
        } else {
            self.len -= 1;
            Some(self.buf[self.len])
        }
    }
}

impl PartialEq for StackChars {
    #[inline]
    fn eq(&self, other: &Self) -> bool {
        **self == **other
    }
}

impl std::ops::Deref for StackChars {
    type Target = [char];
    #[inline]
    fn deref(&self) -> &[char] {
        &self.buf[..self.len]
    }
}

impl std::ops::DerefMut for StackChars {
    #[inline]
    fn deref_mut(&mut self) -> &mut [char] {
        &mut self.buf[..self.len]
    }
}

pub use auto_restore::{EnglishAutoRestore, DEFAULT_ENGLISH_WORDS};
pub use casing::{cycle_text_casing, harmonize_syllable_case, to_title_case, CaseTracker, CasingStyle};
pub use glyph::{base_ascii, QualityModifier, ToneMark as GlyphToneMark, VietnameseGlyph};
pub use engine::{
    to_composite_unicode, Charset, Engine, EngineConfig, EngineOutput, InputMethod, ToneStyle,
    TypingStats, W2UType,
};
pub use habit_learner::{
    CorrectionKind, HabitLearner, DEFAULT_MAX_LOG_BYTES, DEFAULT_PROMOTE_THRESHOLD,
};
pub use macros::MacroTable;
pub use symbols::{lookup_symbol, search_symbols, SymbolEntry, SYMBOL_TABLE};
pub use syllable_parser::{parse_syllable, ParsedSyllable, ToneMark};
pub use telex::TelexEngine;
pub use vietnamese_dict::{
    has_phonology_violation, is_in_vietnamese_dictionary, vietnamese_word_count,
};
pub use vni::VniEngine;
