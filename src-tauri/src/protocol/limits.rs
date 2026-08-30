pub const MAX_FILES_PER_TRANSFER: usize = 100;
pub const MAX_FILE_NAME_BYTES: usize = 255;
pub const MAX_DISPLAY_NAMES_BYTES: usize = 64 * 1024;
pub const MAX_JSON_BODY_BYTES: usize = 1024 * 1024;
pub const MAX_PENDING_PER_SOURCE: usize = 4;
pub const MAX_ACTIVE_UPLOADS: usize = 3;

/// JSON numbers cross the Tauri/JavaScript boundary, where integers above this
/// value cannot be represented exactly.
pub const MAX_SAFE_INTEGER: u64 = 9_007_199_254_740_991;
