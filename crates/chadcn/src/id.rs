use std::fmt;

/// The `id` of an element other elements point at: a dialog, a menu, a tooltip.
///
/// Its own type, so it cannot be swapped with a title or a label, and so a trigger and
/// its target share one value.
///
/// ```
/// const DELETE: chadcn::Id<'static> = chadcn::Id::new("delete-app");
/// assert_eq!(DELETE.to_string(), "delete-app");
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Id<'a>(&'a str);

impl<'a> Id<'a> {
    /// Wraps an id. It is escaped wherever it is written.
    #[must_use]
    pub const fn new(id: &'a str) -> Self {
        Self(id)
    }

    /// The id as text.
    #[must_use]
    pub const fn as_str(self) -> &'a str {
        self.0
    }
}

impl fmt::Display for Id<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.0)
    }
}
