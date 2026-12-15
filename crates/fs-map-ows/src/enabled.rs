//! Which sources the person has enabled.
//!
//! Pattern: Strategy - the host answers whether a name is on its list; the import only asks, it never adds.
use fs_map_module::SourceName;

/// Pattern: Strategy - the host's list of enabled tile sources, read only.
pub trait EnabledSources {
    /// Is `name` enabled by the person?
    fn is_enabled(&self, name: &SourceName) -> bool;
}

/// Pattern: Adapter - a fixed list of enabled names (for the caller that already read the list, and for tests).
#[derive(Clone, Debug, Default)]
pub struct EnabledList(Vec<SourceName>);

impl EnabledList {
    /// The list of `names`.
    #[must_use]
    pub const fn new(names: Vec<SourceName>) -> Self {
        Self(names)
    }
}

impl EnabledSources for EnabledList {
    fn is_enabled(&self, name: &SourceName) -> bool {
        self.0.contains(name)
    }
}
