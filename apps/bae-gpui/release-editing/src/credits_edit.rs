use bae_gpui_bae_kit::{BridgeCredited, BridgeExistingPerson, BridgePersonAssignment};

/// What the person does to a credit field's credits. The field's owner applies it to the
/// credits its form has then, so that an edit made before the form answered the one before it
/// keeps that one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CreditsEdit {
    /// Credit someone after the field's credits.
    Add(BridgeCredited),
    /// Credit a library person in place of a credit that adds a new one.
    Replace {
        credit: BridgeCredited,
        person: BridgeExistingPerson,
    },
    Remove(BridgeCredited),
}

impl CreditsEdit {
    pub fn apply(self, credits: &mut Vec<BridgeCredited>) {
        match self {
            Self::Add(credit) => credits.push(credit),
            Self::Replace { credit, person } => {
                let picked = BridgePersonAssignment::Picked { artist: person, credit_name: None };
                match credits.iter_mut().find(|held| **held == credit) {
                    Some(held) => held.artist = picked,
                    // The new person's credit is gone already, and the person still asked for
                    // this one to be credited.
                    None => credits.push(BridgeCredited { artist: picked, join: None }),
                }
            }
            // A credit that is gone already is what the person asked for.
            Self::Remove(credit) => {
                if let Some(at) = credits.iter().position(|held| *held == credit) {
                    credits.remove(at);
                }
            }
        }
    }
}

/// The name a credit prints: a picked person's chosen credit name or their own, or a new
/// person's printed name or their name.
pub(crate) fn printed_name(credit: &BridgeCredited) -> &str {
    match &credit.artist {
        BridgePersonAssignment::Picked { artist, credit_name } => {
            credit_name.as_ref().map_or(&artist.name, |other| &other.name)
        }
        BridgePersonAssignment::Credit { credit } => {
            credit.credited_as.as_ref().unwrap_or(&credit.name)
        }
    }
}
