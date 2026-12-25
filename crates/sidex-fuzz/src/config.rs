//! Limits on the size of generated values.

/// Limits on the size of generated values.
///
/// Values are usually much smaller, because the generator prefers small sizes.
#[derive(Debug, Clone)]
pub struct Config {
    /// Depth of nesting at which the generator stops recursing where it can. It
    /// then leaves collections empty, omits optional fields, and prefers cases
    /// without payloads.
    pub max_depth: usize,
    /// Maximum number of elements in a sequence, map, or free-form JSON value.
    pub max_collection_len: usize,
    /// Maximum number of characters in a map key.
    pub max_string_len: usize,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            max_depth: 6,
            max_collection_len: 8,
            max_string_len: 16,
        }
    }
}
