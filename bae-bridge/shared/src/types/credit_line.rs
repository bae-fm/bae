//! A credit line as the apps read it: names with typed joins, which each app
//! words in the viewer's language (see `bae_types::credits`).

/// What follows a name in a credit line, other than the plain list
/// separator. The apps word each recognized join from the catalog message
/// `bridge_credit_join_key` names, and show `Unrecognized` as it is. Declares
/// `bae_types::credits::CreditJoin`.
pub type BridgeCreditJoin = bae_types::credits::CreditJoin;

#[uniffi::remote(Enum)]
pub enum BridgeCreditJoin {
    Featuring,
    Ampersand,
    And,
    With,
    Versus,
    /// A join bae does not recognize, as its source wrote it.
    Unrecognized {
        text: String,
    },
}

/// One name of a credit line, and the join after it: `None` for the plain
/// list separator, and for the last name. Declares
/// `bae_types::credits::CreditedName`.
pub type BridgeCreditedName = bae_types::credits::CreditedName;

#[uniffi::remote(Record)]
pub struct BridgeCreditedName {
    pub name: String,
    pub join: Option<BridgeCreditJoin>,
    /// The artist's page, on an album's line and the Details head's; `None`
    /// on any other line.
    pub link: Option<super::BridgePersonLink>,
}

/// A credit line. The apps join each run of names with no join between them
/// with their list formatter, and word the joins between runs. Declares
/// `bae_types::credits::CreditLine`.
pub type BridgeCreditLine = bae_types::credits::CreditLine;

#[uniffi::remote(Record)]
pub struct BridgeCreditLine {
    pub names: Vec<BridgeCreditedName>,
}

/// The catalog message that words a recognized join, taking `{before}` and
/// `{after}`: the text on either side of it. `None` for a join written as
/// its source wrote it.
#[uniffi::export]
pub fn bridge_credit_join_key(join: BridgeCreditJoin) -> Option<String> {
    let word = match join {
        BridgeCreditJoin::Featuring => "featuring",
        BridgeCreditJoin::Ampersand => "ampersand",
        BridgeCreditJoin::And => "and",
        BridgeCreditJoin::With => "with",
        BridgeCreditJoin::Versus => "versus",
        BridgeCreditJoin::Unrecognized { .. } => return None,
    };
    Some(format!("core.credit.join.{word}"))
}
