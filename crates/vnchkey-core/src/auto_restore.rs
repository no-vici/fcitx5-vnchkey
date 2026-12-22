//! User Dictionary of English Bypass Words & Auto-Restore Engine.
//!
//! Ported from OpenViet IME (`dictionary.js`), preventing common English words,
//! developer terms, and user-defined vocabulary from being accented into false
//! Vietnamese diacritics (e.g. `text` -> `têt`, `post` -> `pót`, `window` -> `ưindoư`).

use crate::vietnamese_dict::is_in_vietnamese_dictionary;
use std::collections::HashSet;
use std::hash::{BuildHasherDefault, Hasher};

/// Minimal FNV/FxHasher implementation for fast English bypass lookup.
#[derive(Default, Debug, Clone)]
pub struct FxHasher {
    hash: usize,
}

impl Hasher for FxHasher {
    #[inline]
    fn finish(&self) -> u64 {
        self.hash as u64
    }

    #[inline]
    fn write(&mut self, bytes: &[u8]) {
        const K: usize = 0x517cc1b727220a95;
        for &b in bytes {
            self.hash = (self.hash.rotate_left(5) ^ (b as usize)).wrapping_mul(K);
        }
    }
}

/// High-speed `HashSet` using `FxHasher` for O(1) dictionary lookups.
pub type FastHashSet<T> = HashSet<T, BuildHasherDefault<FxHasher>>;

/// Chuyển chuỗi sang chữ thường trên Stack (Zero Heap Allocation) cho từ ASCII <= 64 bytes.
#[inline]
pub fn with_stack_lowercase<F, R>(s: &str, f: F) -> R
where
    F: FnOnce(&str) -> R,
{
    let trimmed = s.trim();
    if trimmed.is_ascii() && trimmed.len() <= 64 {
        let mut buf = [0u8; 64];
        for (i, &b) in trimmed.as_bytes().iter().enumerate() {
            buf[i] = b.to_ascii_lowercase();
        }
        let lower_str = std::str::from_utf8(&buf[..trimmed.len()]).unwrap_or("");
        f(lower_str)
    } else if trimmed.chars().all(|c| c.is_lowercase()) {
        f(trimmed)
    } else {
        let lower = trimmed.to_lowercase();
        f(&lower)
    }
}
use std::fs;

/// Built-in default list of common English and technical words bypassed by default
/// (ported from OpenViet IME's `COMMON_ENGLISH_WORDS` / `DEFAULT_USER_WORDS`).
pub const DEFAULT_ENGLISH_WORDS: &[&str] = &[
    // Telex trap: words ending with 's' (sắc)
    "vs",
    "always", "access", "address", "alias", "basis", "bonus", "business",
    "campus", "canvas", "census", "chorus", "circus", "class", "corpus",
    "crisis", "cross", "dress", "express", "famous", "focus", "genius", "glass",
    "guess", "hiatus", "loss", "lotus", "mass", "minus", "miss", "news",
    "nexus", "oasis", "paris", "pass", "perhaps", "plus", "press", "process",
    "radius", "series", "sometimes", "species", "status", "success", "texas",
    "versus", "virus", "walrus", "yes",
    // Telex trap: words with 'x' (ngã)
    "ajax", "annex", "box", "complex", "context", "convex", "cortex", "duplex",
    "exact", "exam", "example", "exceed", "except", "excess", "exchange", "excite",
    "exclude", "excuse", "execute", "exercise", "exist", "exit", "expand", "expect",
    "expend", "expense", "expert", "expire", "explain", "explore", "export",
    "extent", "extra", "extreme", "fax", "fix", "galaxy", "index", "latex",
    "linux", "luxury", "matrix", "maximum", "next", "oxide",
    "oxygen", "pixel", "prefix", "reflex", "sax", "suffix",
    "syntax", "tax", "taxi", "text", "toxic", "unix", "vertex",
    // Telex trap: words with 'r' (hỏi)
    "after", "armor", "bear", "better", "Browser", "browser", "care", "center",
    "clear", "color", "core", "cursor", "dear", "doctor", "driver", "error",
    "ever", "factor", "favor", "fear", "filter", "flavor", "for", "gear",
    "harbor", "hard", "hear", "horror", "junior", "labor", "letter", "master",
    "matter", "mayor", "member", "mirror", "modern", "near", "never", "number", "order",
    "other", "over", "paper", "pear", "player", "power", "prior", "rear",
    "render", "router", "sector", "senior", "sensor", "server", "super", "tear",
    "their", "under", "user", "vapor", "vector", "vigor", "water", "wear",
    "worker", "year", "your",
    // Telex trap: words with 'w' (horn/breve: ơ, ư, ă)
    "award", "aware", "away", "awkward", "awkwardly", "bandwidth", "between",
    "down", "downward", "downwards", "dwarf", "forward", "framework", "hardware",
    "homework", "inward", "keyword", "keywords", "malware", "middleware",
    "network", "nowhere", "onward", "outward", "owe", "owes", "password", "passwords",
    "power", "raw", "reward", "saw", "software", "somewhere", "steward", "Subway", "subway",
    "swear", "sweat", "sweater", "sweep", "sweet", "swim", "swing", "switch", "switches",
    "sword", "swore", "sworn", "taiwan", "toward", "towards", "twee", "tweet", "tweets",
    "twice", "twin", "twins", "twist", "twitter", "upward",
    "wait", "wake", "walk", "wall", "wallet", "wallpaper", "want", "war", "ward", "ware",
    "warehouse", "warm", "warn", "warning", "warp", "warranty", "warrior", "wash", "waste",
    "watch", "water", "wave", "wax", "way", "wayland", "weak", "wealth", "weapon", "wear",
    "weather", "web", "webcam", "webhook", "webkit", "webpack", "websocket", "website",
    "wedding", "wednesday", "weed", "week", "weekend", "weekly", "weee", "weigh", "weight",
    "weird", "welcome", "welfare", "well", "went", "were", "west", "western",
    "whale", "what", "whatever", "wheat", "wheel", "when", "whenever", "where", "whereas",
    "wherever", "whether", "which", "while", "whip", "whisper", "whistle", "white",
    "whitelist", "who", "whole", "wholesale", "whom", "whose", "why", "wide", "widely",
    "widget", "widgets", "widow", "width", "wife", "wifi", "wiki", "wikipedia", "wild",
    "wildlife", "will", "willing", "win", "wind", "window", "windows", "wine", "wing",
    "winner", "winter", "wipe", "wire", "wireless", "wiring", "wisdom", "wise", "wish",
    "with", "withdraw", "within", "without", "witness", "wizard", "wolf", "woman", "women",
    "wonder", "wonderful", "wood", "wooden", "wool", "word", "words", "wore", "work",
    "workbook", "worker", "workers", "workflow", "working", "workload", "workout",
    "workplace", "Model", "workspace", "workspaces", "workstation", "world", "worldwide",
    "worm", "worn", "worry", "worse", "worship", "worst", "worth", "worthy", "would",
    "wound", "wrap", "wrapper", "wrath", "wreck", "wrestle", "wrist", "write", "writer",
    "writing", "written", "wrong",
    // Telex trap: words with 'f' (huyền)
    "face", "fact", "fail", "fall", "false", "farm", "fast", "feat",
    "feed", "feel", "feet", "fell", "felt", "few", "figma", "file", "fill",
    "film", "find", "fine", "fire", "firefox", "firm", "first", "fish", "fit",
    "five", "flat", "flight", "floor", "flow", "fly", "folk", "font", "food",
    "foot", "force", "fork", "form", "free", "friend", "from", "front",
    "frontend", "fruit", "full", "fund", "funny", "future", "life", "off", "safe",
    // Telex trap: words with 'j' (nặng)
    "jail", "jar", "javascript", "jaw", "jean", "jeep", "jelly", "jest", "jet",
    "jewel", "jig", "jinx", "job", "jockey", "jog", "join", "joint", "joke",
    "jolly", "jolt", "journal", "journey", "joy", "json", "judge", "judo",
    "jug", "juggle", "juggler", "juice", "jumbo", "jump", "jumper", "junction",
    "jungle", "junk", "junkie", "jupiter", "juror", "jury", "just", "justice",
    "justify",
    // Tech, Developer & Linux Words
    "in", "or", "of", "if", "on", "to", "at", "by", "do", "go", "no", "so", "up",
    // Tier-2 high-frequency English words (prefer English on Space; 2x Backspace reverts to VN)
    "is", "us", "her", "nor", "gas", "see", "goo", "ax", "ex", "ox", "hose", "rose", "pose",
    "far", "fee", "war",
    "alacritty", "api", "app", "arch", "assets", "async", "await", "back", "base",
    "bash", "because", "best", "blog", "branch", "bug", "build", "bundle", "cargo",
    "case", "catch", "cell", "chat", "chrome", "circle", "city", "class", "click",
    "client", "clone", "cloud", "cmake", "cocoa", "code", "commit", "component", "config",
    "console", "const", "cost", "could", "count", "crates", "css", "data", "date",
    "debug", "deploy", "dev", "developer", "diff", "disk", "dist", "div", "docker",
    "dom", "download", "edge", "egui", "electron", "email", "env", "escape", "even",
    "extension", "facebook", "fcitx", "fcitx5", "fetch", "flatpak", "fn", "format",
    "game", "gate", "general", "get", "gift", "git", "github", "gitlab", "gnome",
    "going", "gone", "good", "google", "graphql", "great", "grpc", "group", "guard",
    "guest", "guide", "have", "helm", "home", "hook", "host", "html", "http",
    "https", "hyprland", "ibus", "icon", "iframe", "image", "impl", "import",
    "input", "install", "internet", "into", "issue", "jest", "k8s", "kafka",
    "kde", "kernel", "key", "kitty", "know", "kubectl", "last", "lead", "let",
    "license", "like", "line", "link", "lint", "list", "load", "local", "log",
    "look", "lost", "macos", "make", "makepkg", "match", "math", "merge", "meta",
    "minify", "modal", "mode", "mod", "momo", "mongodb", "module", "mono", "most", "must", "mysql",
    "need", "neovim", "net", "network", "nextjs", "nginx", "ninja", "node", "none",
    "npm", "null", "nuxt", "nvim", "offline", "online", "only", "open", "output",
    "package", "pacman", "page", "password", "past", "patch", "path", "people",
    "ping", "pip", "plasma", "playwright", "plugin", "pnpm", "point", "port",
    "post", "postgres", "postgresql", "print", "prisma", "props", "proto",
    "protobuf", "pub", "public", "pull", "push", "pytest", "python", "rate",
    "react", "read", "readme", "rebase", "redis", "refactor", "regex", "release", "repo",
    "request", "response", "rest", "restore", "return", "road", "rust", "rustc", "saas",
    "safari", "save", "screen", "script", "scss", "seed", "self", "semver",
    "service", "setup", "shell", "site", "some", "sort", "source", "span",
    "sql", "sqlite", "ssh", "stash", "state", "steam", "string", "struct",
    "style", "sudo", "svelte", "sway", "sync", "system", "tab", "tag", "tailwind",
    "take", "target", "task", "tauri", "terminal", "terraform", "tesla", "test",
    "that", "them", "then", "think", "time", "tmux", "token", "toml", "tool",
    "trait", "true", "type", "ubuntu", "undefined", "update", "upload", "url",
    "use", "utf8", "version", "video", "view", "vim", "vite", "vitest",
    "void", "vscode", "vulkan", "wasm", "wezterm", "while", "yaml", "yarn",
    "yay", "zip", "zsh",
    "icon16", "icon32", "icon48", "icon64", "icon128", "icon256",
    "base64", "sha256", "md5", "mp3", "mp4", "h264", "ipv4", "ipv6",
    "win32", "win64", "x64", "arm64", "es6", "css3", "html5", "web3", "oauth2", "http2",
    "2d", "3d", "4k", "8k",
];

/// Vietnamese Telex input sequences that happen to spell common English words (`thí`, `thế`, `thể`, `rết`, `cháo`, `cả`, `bả`, `tã`, `cô`, `bơ`, `sĩ`, `vả`)
/// and must never override valid Vietnamese words unless the user explicitly forces them.
const VIETNAMESE_COLLISION_EXCEPTIONS: &[&str] = &[
    "as", "os",
    "this", "these", "there", "those", "has", "his", "bus", "can", "man", "son", "con",
    "chaos", "its", "boss", "less", "reset", "must",
    "max", "mix", "sex", "six", "var",
    // Tier-1 high-frequency Vietnamese words (prefer Vietnamese over English)
    "car", "bar", "sir", "tax", "chef",
    "bee", "lee", "tee", "tree",
    "too", "boo", "coo", "moo", "zoo",
    "how", "now", "cow", "bow", "low", "row", "sow", "tow", "vow",
    "our", "tour",
];

/// High-speed dictionary for English auto-restore and user custom bypass words.
#[derive(Debug, Clone)]
pub struct EnglishAutoRestore {
    keywords: FastHashSet<String>,
}

impl EnglishAutoRestore {
    /// Creates a new auto-restore dictionary loaded with the built-in English bypass words.
    pub fn new() -> Self {
        let mut keywords = FastHashSet::with_capacity_and_hasher(
            DEFAULT_ENGLISH_WORDS.len() + 64,
            BuildHasherDefault::default(),
        );
        for &word in DEFAULT_ENGLISH_WORDS {
            let clean = word.trim().to_lowercase();
            if !clean.is_empty() {
                keywords.insert(clean);
            }
        }
        Self { keywords }
    }

    /// Loads user dictionary words from a configuration file (one word per line).
    /// Merges with the built-in English dictionary.
    pub fn load_from_file(&mut self, path: &str) {
        if let Ok(content) = fs::read_to_string(path) {
            self.keywords.clear();
            for &word in DEFAULT_ENGLISH_WORDS {
                let clean = word.trim().to_lowercase();
                if !clean.is_empty() {
                    self.keywords.insert(clean);
                }
            }
            for line in content.lines() {
                let trimmed = line.trim().to_lowercase();
                if !trimmed.is_empty() && !trimmed.starts_with('#') {
                    self.keywords.insert(trimmed);
                }
            }
        }
    }

    /// Dynamically inserts a learned word into the in-memory bypass dictionary.
    pub fn add_keyword(&mut self, word: &str) {
        let clean = word.trim().to_lowercase();
        if clean.len() >= 2 && !clean.chars().any(|c| c.is_ascii_digit()) {
            self.keywords.insert(clean);
        }
    }

    /// Removes a word from the in-memory bypass dictionary (e.g. when unlearned/deleted by user).
    pub fn remove_keyword(&mut self, word: &str) {
        let clean = word.trim().to_lowercase();
        self.keywords.remove(&clean);
    }

    /// Checks if the raw keystroke sequence forms an English or user-bypassed keyword.
    #[inline]
    pub fn is_english_keyword(&self, raw: &str) -> bool {
        with_stack_lowercase(raw, |clean| {
            if clean.len() < 2 || clean.chars().any(|c| c.is_ascii_digit()) {
                return false;
            }
            if VIETNAMESE_COLLISION_EXCEPTIONS.contains(&clean) {
                return false;
            }
            self.keywords.contains(clean)
        })
    }

    /// Determines if `current_word` (transformed from `raw_strokes`) should be restored
    /// to `raw_strokes` based on the User Dictionary and Built-in Vietnamese Dictionary.
    pub fn should_restore(&self, raw_strokes: &str, current_word: &str, use_dictionary: bool) -> bool {
        static EMPTY: std::sync::OnceLock<std::collections::HashSet<String>> = std::sync::OnceLock::new();
        let empty = EMPTY.get_or_init(std::collections::HashSet::new);
        self.should_restore_with_options(raw_strokes, current_word, use_dictionary, true, empty, false, false)
    }

    /// Extended `should_restore` with explicit toggles for acronym bypass, collision preference, and frequency disambiguation.
    #[allow(clippy::too_many_arguments)]
    pub fn should_restore_with_options(
        &self,
        raw_strokes: &str,
        current_word: &str,
        use_dictionary: bool,
        acronym_bypass: bool,
        user_vietnamese_words: &std::collections::HashSet<String>,
        collision_prefers_vietnamese: bool,
        frequency_disambiguation: bool,
    ) -> bool {
        let raw_trimmed = raw_strokes.trim();
        let cur_trimmed = current_word.trim();
        with_stack_lowercase(raw_trimmed, |raw_clean| {
            with_stack_lowercase(cur_trimmed, |cur_clean| {
                // Rule 1: Never restore VNI digit sequences or very short words (< 2 raw strokes or <= 1 char result)
                if raw_clean.len() < 2
                    || cur_clean.chars().count() <= 1
                    || raw_clean.chars().any(|c| c.is_ascii_digit())
                {
                    return false;
                }

                // Rule 1b: Protect ALL-CAPS acronyms (2..=5 chars, e.g. OS, IOS, VPS, NAS, AWS, FPS)
                // when the transformed result is not a valid Vietnamese dictionary word.
                if acronym_bypass {
                    let is_all_caps_acronym = raw_trimmed.len() >= 2
                        && raw_trimmed.len() <= 5
                        && raw_trimmed.chars().all(|c| c.is_ascii_uppercase())
                        && raw_trimmed != cur_trimmed;
                    if is_all_caps_acronym
                        && !is_in_vietnamese_dictionary(cur_clean)
                        && !user_vietnamese_words.contains(cur_clean)
                    {
                        return true;
                    }
                }

                // Rule 2: Protect common Vietnamese collision words ("this" -> "thí", "these" -> "thế", "there" -> "thể")
                if VIETNAMESE_COLLISION_EXCEPTIONS.contains(&raw_clean)
                    && (is_in_vietnamese_dictionary(cur_clean)
                        || user_vietnamese_words.contains(cur_clean))
                {
                    return false;
                }

                // Rule 3: If User Dictionary is enabled and raw_strokes is in the English/User dictionary:
                // - Restore if raw_strokes is >= 4 chars (e.g. "text", "post", "cost", "user", "window", "linux")
                // - Or restore if the resulting 2-3 letter word is NOT in the Vietnamese dictionary (e.g. "fix" -> "fĩ", "web" -> "ưeb", "yes" -> "ýe")
                // - If collision_prefers_vietnamese is ON, keep Vietnamese when the transformed result is a valid Vietnamese word.
                if use_dictionary && self.keywords.contains(raw_clean) {
                    let cur_is_vietnamese =
                        is_in_vietnamese_dictionary(cur_clean) || user_vietnamese_words.contains(cur_clean);
                    if cur_is_vietnamese {
                        if collision_prefers_vietnamese {
                            return false;
                        }
                        if frequency_disambiguation {
                            let prefer_vn = crate::english_frequency::scores(raw_clean)
                                .map(|(en, vn)| vn >= 120 && en <= vn.saturating_add(20))
                                .unwrap_or(false);
                            if prefer_vn {
                                return false;
                            }
                        }
                    }
                    if raw_clean.len() >= 4 || !cur_is_vietnamese {
                        return true;
                    }
                }

                false
            })
        })
    }
}

impl Default for EnglishAutoRestore {
    fn default() -> Self {
        Self::new()
    }
}
