use bae_bridge_albums::{
    BridgeArtistSortCriterion, BridgeArtistSortField, BridgeComposerSortCriterion,
    BridgeComposerSortField,
};
use bae_gpui_bae_kit::{BridgeError, BridgeSortCriterion, BridgeSortDirection, BridgeSortField};

/// The supported fields, defaults and file name of a library view's sort.
pub trait SortCriterionField: Copy + Eq + 'static {
    type Criterion;
    const FIELDS: &'static [(Self, &'static str)];
    const FILE: &'static str;
    const DEFAULT: (Self, BridgeSortDirection);

    fn criterion(field: Self, direction: BridgeSortDirection) -> Self::Criterion;

    /// The field's name in the saved sort, the same in every language.
    fn name(self) -> &'static str {
        let named = Self::FIELDS.iter().find(|(field, _)| *field == self);
        named.expect("FIELDS lists every field").1
    }
}

macro_rules! sort_fields {
    ($field:ident, $criterion:ident, $file:literal, $default:ident, $direction:ident;
        $($variant:ident => $name:literal),+ $(,)?) => {
        impl SortCriterionField for $field {
            type Criterion = $criterion;
            const FIELDS: &'static [(Self, &'static str)] = &[$((Self::$variant, $name),)+];
            const FILE: &'static str = $file;
            const DEFAULT: (Self, BridgeSortDirection) = (Self::$default, BridgeSortDirection::$direction);

            fn criterion(field: Self, direction: BridgeSortDirection) -> Self::Criterion {
                $criterion { field, direction }
            }
        }
    };
}

sort_fields! {
    BridgeSortField, BridgeSortCriterion, "librarySortCriteria.json", DateAdded, Descending;
    Title => "title", Artist => "artist", Year => "year", DateAdded => "dateAdded",
}
sort_fields! {
    BridgeArtistSortField, BridgeArtistSortCriterion, "libraryArtistSortCriteria.json", Name, Ascending;
    Name => "name", AlbumCount => "albumCount",
}
sort_fields! {
    BridgeComposerSortField, BridgeComposerSortCriterion, "libraryComposerSortCriteria.json", Name, Ascending;
    Name => "name", WorkCount => "workCount", LinkedReleaseCount => "linkedReleaseCount",
}

#[derive(Clone, PartialEq, Eq)]
pub struct SortCriteria<F>(pub(crate) Vec<(F, BridgeSortDirection)>);

impl<F: SortCriterionField> Default for SortCriteria<F> {
    fn default() -> Self {
        Self(vec![F::DEFAULT])
    }
}

impl<F: SortCriterionField> SortCriteria<F> {
    pub fn terms(&self) -> &[(F, BridgeSortDirection)] {
        &self.0
    }

    pub fn bridge(&self) -> Vec<F::Criterion> {
        self.0.iter().map(|(field, direction)| F::criterion(*field, *direction)).collect()
    }

    pub fn add(&mut self, field: F) {
        if !self.has(field) {
            self.0.push((field, BridgeSortDirection::Ascending));
        }
    }

    pub fn replace(&mut self, field: F, with: F) -> Result<(), BridgeError> {
        let index = self.index(field)?;
        if !self.has(with) {
            self.0[index].0 = with;
        }
        Ok(())
    }

    pub fn set_direction(
        &mut self,
        field: F,
        direction: BridgeSortDirection,
    ) -> Result<(), BridgeError> {
        let index = self.index(field)?;
        self.0[index].1 = direction;
        Ok(())
    }

    fn index(&self, field: F) -> Result<usize, BridgeError> {
        self.0
            .iter()
            .position(|term| term.0 == field)
            .ok_or_else(|| BridgeError::internal("The current sort does not include that field"))
    }

    pub fn remove(&mut self, field: F) {
        if self.0.len() > 1 {
            self.0.retain(|term| term.0 != field);
        }
    }

    pub(crate) fn has(&self, field: F) -> bool {
        self.0.iter().any(|term| term.0 == field)
    }
}
