//! Built-in macro presets shared across all platform frontends.

/// Saigon Xưa traditional macro preset content.
pub const SAIGON_MACRO_CONTENT: &str = include_str!("../../../presets/saigon-xua-macro.conf");

/// Developer & Git macro preset content.
pub const DEV_GIT_MACRO_CONTENT: &str = include_str!("../../../presets/dev-git-macro.conf");

/// Math & Science macro preset content.
pub const MATH_SCIENCE_MACRO_CONTENT: &str =
    include_str!("../../../presets/math-science-macro.conf");
