//! Popup roles belong to a toplevel's stack even when GPUI drops windows
//! out of order. Only the stack hands out roles for destruction.
pub(super) struct PopupStack<Id, Role> {
    entries: Vec<Entry<Id, Role>>,
}

struct Entry<Id, Role> {
    surface: Id,
    root: Id,
    role: Role,
}

impl<Id, Role> Default for PopupStack<Id, Role> {
    fn default() -> Self {
        Self {
            entries: Vec::new(),
        }
    }
}

impl<Id: Eq + Clone, Role> PopupStack<Id, Role> {
    pub(super) fn push(&mut self, surface: Id, parent: Id, role: Role) {
        let root = self
            .entries
            .iter()
            .find(|entry| entry.surface == parent)
            .map_or(parent, |entry| entry.root.clone());
        self.entries.push(Entry {
            surface,
            root,
            role,
        });
    }

    /// Take this popup and everything above it, or all popups of a toplevel.
    /// A later drop of any already-dismissed window is a no-op.
    pub(super) fn dismiss(&mut self, surface: &Id) -> Vec<(Id, Role)> {
        let Some(first) = self
            .entries
            .iter()
            .position(|entry| &entry.surface == surface || &entry.root == surface)
        else {
            return Vec::new();
        };
        let root = self.entries[first].root.clone();
        let mut dismissed: Vec<_> = self
            .entries
            .extract_if(first.., |entry| entry.root == root)
            .map(|entry| (entry.surface, entry.role))
            .collect();
        dismissed.reverse();
        dismissed
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn close_lower_popup_dismisses_newer_roles_exactly_once() {
        let mut stack = PopupStack::default();
        stack.push(2, 1, "panel");
        stack.push(3, 2, "child");
        stack.push(4, 1, "replacement");
        assert_eq!(
            stack.dismiss(&2),
            [(4, "replacement"), (3, "child"), (2, "panel")]
        );
        for id in [3, 4, 2, 1] {
            assert!(stack.dismiss(&id).is_empty());
        }
    }

    #[test]
    fn toplevel_teardown_preserves_other_stacks() {
        let mut stack = PopupStack::default();
        stack.push(2, 1, 'a');
        stack.push(6, 5, 'b');
        stack.push(3, 2, 'c');
        stack.push(4, 3, 'd');
        assert_eq!(stack.dismiss(&4), [(4, 'd')]);
        assert_eq!(stack.dismiss(&1), [(3, 'c'), (2, 'a')]);
        assert_eq!(stack.dismiss(&5), [(6, 'b')]);
    }
}
