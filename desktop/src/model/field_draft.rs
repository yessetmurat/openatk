//! Text typed into a numeric field and not yet confirmed by the mouse.

/// A numeric field whose typed text the model holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Field {
    /// The DPI of the stage at this index, counted from 0.
    Stage(usize),
    /// The sensor angle.
    Angle,
}

/// Text typed into a numeric field and not yet confirmed by the mouse.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct FieldDraft {
    pub(super) field: Field,
    pub(super) text: String,
    /// Whether this draft's write is in flight: the field keeps showing it until the mouse
    /// answers, so it does not flash the old value, and it is never written twice.
    pub(super) is_sent: bool,
}
