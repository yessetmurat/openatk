//! One entry of a picker.

/// One entry of a picker.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PickerChoice<T> {
    /// The value the entry stands for.
    pub value: T,
    /// Whether the user can pick the entry. A value the mouse reports outside the offered list is
    /// shown, but never written.
    pub is_selectable: bool,
}

impl<T: Copy + PartialOrd> PickerChoice<T> {
    /// Returns the entries of `options`, which are in ascending order, with `current` in its place
    /// among them as a disabled entry when it is not listed.
    #[must_use]
    pub fn list(options: &[T], current: Option<T>) -> Vec<Self> {
        let mut choices: Vec<Self> = options
            .iter()
            .map(|&value| Self {
                value,
                is_selectable: true,
            })
            .collect();

        if let Some(current) = current.filter(|current| !options.contains(current)) {
            let index = options
                .iter()
                .position(|&option| option > current)
                .unwrap_or(options.len());

            choices.insert(
                index,
                Self {
                    value: current,
                    is_selectable: false,
                },
            );
        }

        choices
    }
}

#[cfg(test)]
mod tests;
