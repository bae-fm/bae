use super::*;
use bae_bridge_shared::BridgeMemberRef;

/// A calendar day: the date the playing device showed when a play began.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Record)]
pub struct BridgeDay {
    pub year: i32,
    /// From 1 for January.
    pub month: u8,
    pub day: u8,
}
impl BridgeDay {
    fn from_core(day: time::Date) -> Self {
        Self { year: day.year(), month: u8::from(day.month()), day: day.day() }
    }
}

/// One play as History lists it: the track, when it began, the day it was
/// played and whose it is.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct BridgeHistoryPlay {
    pub id: String,
    pub track: BridgeListedTrack,
    /// When the play began, as Unix epoch milliseconds; the app formats it.
    pub started_at: i64,
    /// The day the play was played on, as the playing device's calendar
    /// showed it.
    pub played_on: BridgeDay,
    /// Whether this is the newest play the list shows of its day, which
    /// starts the day's heading.
    pub opens_day: bool,
    /// Whose play it is.
    pub member: BridgeMemberRef,
}
impl BridgeHistoryPlay {
    pub(crate) fn from_core(value: bae_views::history::HistoryRow) -> Self {
        use bae_util::timestamp::StoredTimestamp as _;
        let bae_views::history::HistoryRow { id, track, started_at, played_on, opens_day, member } =
            value;
        Self {
            id: id.to_string(),
            track: BridgeListedTrack::from_core(track),
            started_at: started_at.unix_timestamp_millis(),
            played_on: BridgeDay::from_core(played_on),
            opens_day,
            member: BridgeMemberRef::from_core(member),
        }
    }
}

/// A person whose plays History's menu offers to show.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeHistoryMember {
    /// Their member id, which History's list takes to show their plays.
    pub member: String,
    pub name: String,
    /// Whether History shows this person's plays.
    pub chosen: bool,
}
impl BridgeHistoryMember {
    pub(crate) fn from_core(value: bae_views::history::HistoryMember) -> Self {
        let bae_views::history::HistoryMember { member, name, chosen } = value;
        Self { member: member.to_string(), name, chosen }
    }
}

/// Whose plays History shows, as its menu names them.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeHistoryShown {
    Everyone,
    Member { name: String },
}
impl BridgeHistoryShown {
    pub(crate) fn from_core(value: bae_views::history::HistoryShown) -> Self {
        match value {
            bae_views::history::HistoryShown::Everyone => Self::Everyone,
            bae_views::history::HistoryShown::Member { name } => Self::Member { name },
        }
    }
}
