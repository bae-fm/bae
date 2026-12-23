use bae_gpui_bae_kit::BridgeSortDirection;

use crate::sort_criterion_representable::{SortCriteria, SortCriterionField};

/// One criterion of the sort row.
pub struct SortCriterionPill<F> {
    pub field: F,
    pub direction: BridgeSortDirection,
    /// The fields the other pills sort by.
    pub taken_fields: Vec<F>,
}

/// The sort row's pills and the fields its menus can offer.
pub struct SortCriterionChoices<F> {
    pub pills: Vec<SortCriterionPill<F>>,
    pub available_fields: Vec<F>,
}

impl<F: SortCriterionField> SortCriterionChoices<F> {
    pub fn new(criteria: &SortCriteria<F>) -> Self {
        let pills = criteria
            .terms()
            .iter()
            .map(|&(field, direction)| SortCriterionPill {
                field,
                direction,
                taken_fields: criteria
                    .terms()
                    .iter()
                    .map(|term| term.0)
                    .filter(|other| *other != field)
                    .collect(),
            })
            .collect();
        let available_fields = F::FIELDS
            .iter()
            .map(|(field, _)| *field)
            .filter(|field| !criteria.has(*field))
            .collect();
        Self { pills, available_fields }
    }

    /// A sort keeps at least one field.
    pub fn can_remove(&self) -> bool {
        self.pills.len() > 1
    }
}
