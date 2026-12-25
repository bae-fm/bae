use super::super::*;

mirror_enum! {
    BridgePersonAssignment = bae_import::PersonAssignment,
    from_core: pub fn,
    into_core: pub fn,
    variants: {
        Picked { artist: (BridgeExistingPerson), credit_name: (opt BridgeOtherName) },
        Credit { credit: (BridgeArtistCredit) },
    },
}

mirror_struct! {
    BridgeCredited = bae_import::Credited,
    from_core: pub fn,
    into_core: pub fn,
    fields: { artist: (BridgePersonAssignment), join },
}

mirror_struct! {
    #[cfg(desktop)]
    BridgeCreditPlace = bae_import::CreditPlace,
    into_core: fn,
    fields: { at, artist: (BridgePersonAssignment) },
}

mirror_enum! {
    #[cfg(desktop)]
    BridgeCreditsEdit = bae_import::CreditsEdit,
    into_core: pub fn,
    variants: {
        Add(credit: (BridgeCredited)),
        Replace { credit: (BridgeCreditPlace), artist: (BridgeExistingPerson) },
        Remove(credit: (BridgeCreditPlace)),
    },
}

mirror_enum! {
    #[cfg(desktop)]
    BridgeTrackChange = bae_import::TrackChange,
    into_core: pub fn,
    variants: {
        Title(title),
        Artists(edit: (BridgeCreditsEdit)),
    },
}

mirror_enum! {
    BridgeTrackPersonAssignments = bae_import::TrackPersonAssignments,
    into_core: pub fn,
    variants: {
        AlbumPeople,
        Explicit(assignments: (each BridgeCredited)),
    },
}

/// Not a `mirror_struct`: the editor draws the rows core lays out
/// ([`bae_import::RawPressingEdit::label_rows`]) and a form's rows come back
/// from them.
impl BridgeRawPressingEdit {
    pub fn from_core(pressing: bae_import::RawPressingEdit) -> Self {
        let media_is_empty = pressing.media_is_empty();
        let discogs_details_are_empty = pressing.discogs_details_are_empty();
        Self {
            labels: pressing.label_rows().into_iter().map(BridgeLabelRow::from_core).collect(),
            barcodes: pressing
                .barcode_rows()
                .into_iter()
                .map(BridgeBarcodeRow::from_core)
                .collect(),
            year: pressing.year,
            facts: BridgePressingFacts::from_core(pressing.facts),
            media_is_empty,
            discogs_details_are_empty,
        }
    }

    pub fn into_core(self) -> bae_import::RawPressingEdit {
        bae_import::RawPressingEdit {
            year: self.year,
            labels: self.labels.into_iter().map(BridgeLabelRow::into_core).collect(),
            barcodes: self.barcodes.into_iter().map(|row| row.barcode).collect(),
            facts: self.facts.into_core(),
        }
    }
}

impl BridgeListPlace {
    fn of_row<T>(row: &bae_import::ListRow<T>) -> Self {
        Self { labelled: row.labelled, adds_row: row.adds_row }
    }
}

impl BridgeLabelRow {
    fn from_core(row: bae_import::ListRow<bae_import::RawLabelEdit>) -> Self {
        let place = BridgeListPlace::of_row(&row);
        let removal_name = if row.row.name.is_empty() {
            row.row.catalog_number.clone()
        } else {
            row.row.name.clone()
        };
        Self {
            label: BridgeRawLabelEdit {
                name: row.row.name,
                catalog_number: row.row.catalog_number,
            },
            place,
            removal_name,
        }
    }

    fn into_core(self) -> bae_import::RawLabelEdit {
        self.label.into_core()
    }
}

impl BridgeBarcodeRow {
    fn from_core(row: bae_import::ListRow<String>) -> Self {
        let place = BridgeListPlace::of_row(&row);
        Self { barcode: row.row, place }
    }
}

/// The editor shows and sends a label row's name and number alone: the ids a
/// catalog gave the row stay in the core, which gives them back to a row that
/// keeps the name they came with.
impl BridgeRawLabelEdit {
    pub fn into_core(self) -> bae_import::RawLabelEdit {
        bae_import::RawLabelEdit {
            name: self.name,
            catalog_number: self.catalog_number,
            ..Default::default()
        }
    }
}

/// Not a `mirror_struct`: a track's artists reach the apps in its row's artist
/// field, so the copy leaves them out.
impl BridgeRawTrackEdit {
    pub fn from_core(value: bae_import::RawTrackEdit) -> Self {
        let bae_import::RawTrackEdit { id, title, person_assignments: _, file } = value;
        Self { id, title, file: file.map(BridgeAudioFile::from_core) }
    }
}

mirror_struct! {
    BridgePressingOffers = bae_import::PressingOffers,
    from_core: pub fn,
    fields: {
        media: (each BridgeMedium),
        discogs_details: (each BridgeDiscogsDetail),
    },
}

/// Not a `mirror_struct`: the form's tracks reach the apps on the track
/// table's sides and its album artists in their own field's read, never inside
/// the form's values, so the copy leaves both out.
impl BridgeRawReleaseEdit {
    pub fn from_core(value: bae_import::RawReleaseEdit) -> Self {
        let bae_import::RawReleaseEdit {
            album_title,
            album_person_assignments: _,
            album_year,
            pressing,
            tracks: _,
        } = value;
        Self { album_title, album_year, pressing: BridgeRawPressingEdit::from_core(pressing) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn removing_a_label_names_the_label_or_its_catalog_number() {
        let rows = bae_import::ListRow::of_labels(&[
            bae_import::RawLabelEdit {
                name: "Label Name".to_string(),
                catalog_number: "R-17".to_string(),
                ..Default::default()
            },
            bae_import::RawLabelEdit { catalog_number: "R-20".to_string(), ..Default::default() },
        ]);
        let names: Vec<_> =
            rows.into_iter().map(|row| BridgeLabelRow::from_core(row).removal_name).collect();
        assert_eq!(names, ["Label Name", "R-20"]);
    }
}
