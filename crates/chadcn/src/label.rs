/// The accessible name of a control: a field's label, an icon button's name, a table's
/// caption.
///
/// Its own type, so a component cannot be built without one and it cannot be swapped
/// with a `name` or a value.
///
/// ```
/// let label = chadcn::Label("Email");
/// assert_eq!(label.0, "Email");
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[allow(
    clippy::exhaustive_structs,
    reason = "a one-field name; a second field would be another type"
)]
pub struct Label<'a>(pub &'a str);
