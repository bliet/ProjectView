//! Pinned projects: they come first in the list, in an order the user
//! chooses. Pins are project paths, so a pin of a project that is gone (or
//! lives under another root folder) is kept but matches nothing.

use std::path::{Path, PathBuf};

/// Projects (or anything with a project path) in list order: the pinned
/// ones first, in pin order, then the others in the order given.
pub fn arrange_pinned<T>(
    mut items: Vec<T>,
    pinned: &[PathBuf],
    path_of: impl Fn(&T) -> &Path,
) -> Vec<T> {
    // A stable sort keeps the unpinned items in their order.
    items.sort_by_key(|item| pin_index(pinned, path_of(item)).unwrap_or(usize::MAX));
    items
}

/// The position of `path` among the pins, if it is pinned.
pub fn pin_index(pinned: &[PathBuf], path: &Path) -> Option<usize> {
    pinned.iter().position(|pin| pin == path)
}

/// Pins `path` (as the last pin) or unpins it. Returns whether it is pinned
/// now.
pub fn toggle_pin(pinned: &mut Vec<PathBuf>, path: &Path) -> bool {
    match pin_index(pinned, path) {
        Some(index) => {
            pinned.remove(index);
            false
        }
        None => {
            pinned.push(path.to_path_buf());
            true
        }
    }
}

/// Moves the pin `from` to the place of the pin `to`: moving down puts it
/// after `to`, moving up before it. Returns whether the order changed;
/// nothing happens unless both are pinned.
pub fn move_pin(pinned: &mut Vec<PathBuf>, from: &Path, to: &Path) -> bool {
    let (Some(from_index), Some(to_index)) = (pin_index(pinned, from), pin_index(pinned, to))
    else {
        return false;
    };
    if from_index == to_index {
        return false;
    }
    let pin = pinned.remove(from_index);
    pinned.insert(to_index, pin);
    true
}
