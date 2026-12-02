//! The labels of an edition line: each label followed by its own catalog
//! numbers.

use super::ReleaseLabel;
use crate::text_match::{catalog_key, same_label_name};

/// One entry of an edition line's labels: a label with the catalog numbers it
/// gives the pressing, or a catalog number stated with no label.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EditionLabel {
    /// `None` for a number stated with no label.
    pub name: Option<String>,
    /// The numbers this label gives the pressing, each once, in the order
    /// they are stated.
    pub catalog_numbers: Vec<String>,
}

/// `labels` as the edition line prints them, in the order each first appears.
/// A label's name shows once with every number stated under it, whichever
/// spelling of the name states it ([`same_label_name`]). Each label prints
/// its own numbers, so two labels stating one number each print it. A number
/// stated with no label is an entry of its own.
pub fn edition_labels(labels: &[ReleaseLabel]) -> Vec<EditionLabel> {
    let mut entries: Vec<EditionLabel> = Vec::new();
    for label in labels {
        let number = label.catalog_number().map(str::to_string);
        let Some(name) = label.name() else {
            entries
                .push(EditionLabel { name: None, catalog_numbers: number.into_iter().collect() });
            continue;
        };
        let shown = entries
            .iter_mut()
            .find(|entry| entry.name.as_deref().is_some_and(|shown| same_label_name(shown, name)));
        match shown {
            Some(entry) => {
                if let Some(number) = number {
                    let key = catalog_key(&number);
                    if !entry.catalog_numbers.iter().any(|shown| catalog_key(shown) == key) {
                        entry.catalog_numbers.push(number);
                    }
                }
            }
            None => entries.push(EditionLabel {
                name: Some(name.to_string()),
                catalog_numbers: number.into_iter().collect(),
            }),
        }
    }
    entries
}

#[cfg(test)]
#[path = "edition_labels_tests.rs"]
mod tests;
