//! How this device stands with bae's relay, through which the library's other
//! devices reach the computer that keeps it where no address answers.

use std::time::SystemTime;

use bae_store::DbError;
use coven::{ComputerRoute, RelayServing, RelayVouch};
use rusqlite::types::Value;

use super::SyncStatus;

/// Whether the person turned the relay on for the library that this computer
/// keeps.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RelaySwitch {
    On,
    Off,
}

/// What this device shows of the relay.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Relay {
    /// This computer keeps the library.
    Computer(ComputerAtRelay),
    /// Another computer keeps it.
    Device(DeviceAtRelay),
}

/// How the computer that keeps the library stands with the relay.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ComputerAtRelay {
    /// The person has the relay off.
    Off,
    /// The library opened, or the person turned the relay on, and the computer
    /// connects for the first time.
    Connecting,
    /// It is on, and the computer has no connection to it: the relay can't be
    /// reached or refuses it, or the computer doesn't serve at all.
    NotConnected,
    /// No phone vouches for the computer, so no device reaches it through the
    /// relay.
    WaitingForVouch,
    /// Devices reach the computer through the relay.
    Running,
    /// The computer used up what the relay carries in a day, until then.
    OverLimit { until: SystemTime },
    /// The relay's owner blocked the computer.
    Blocked,
}

/// How a device that uses the library stands with the relay: the relay carries
/// its connection, or it is a phone that vouches or may, or both.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DeviceAtRelay {
    /// The relay carries this device's connection to the computer now.
    pub carries_connection: bool,
    /// How this phone stands as one that vouches for the computer. None on
    /// another device, and while the computer has the relay off.
    pub vouch: Option<PhoneVouch>,
}

/// How a phone stands as one that vouches for the computer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PhoneVouch {
    pub standing: VouchStanding,
    /// When the vouch that the phone has ends. A renewal that failed leaves it.
    pub until: Option<SystemTime>,
    /// When the phone asks again, where a time decides that. It is no promise
    /// that the relay then agrees.
    pub next: Option<SystemTime>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VouchStanding {
    /// The phone vouches for the computer.
    Vouches,
    /// It asks for a vouch or a renewal now.
    Asking,
    /// The computer doesn't know the phone's key, so the phone has to connect
    /// to it once, such as on the computer's own network.
    NeedsConnection,
    /// The relay, the computer, the phone or the service of its maker doesn't
    /// answer or refuses for now.
    NoAnswer,
    /// The phone vouches for as many computers as the relay takes of one.
    TooManyComputers,
    /// This phone, or bae as it is installed on it, can't prove itself to the
    /// relay.
    CannotAttest,
}

// How this device stands with the relay, in one row: coven's state of it, and
// the person's switch where this computer keeps the library.
coven::fragment!(
    RelayStanding complete {
        route: Option<coven::ComputerRoute>,
        serving: Option<coven::RelayServing>,
        serving_until: Option<i64>,
        vouch: Option<coven::RelayVouch>,
        vouch_until: Option<i64>,
        vouch_next: Option<i64>,
        turned_on: Option<bool>,
    },
    r#"
    SELECT status.route, status.relay_serving AS serving, status.relay_until AS serving_until,
           status.relay_vouch AS vouch, status.relay_vouch_until AS vouch_until,
           status.relay_vouch_next AS vouch_next, switch.turned_on
    FROM coven_sync_status AS status
    LEFT JOIN sync_relay AS switch ON 1
"#
);

impl RelayStanding {
    /// What this device shows of the relay: nothing where the library is not on
    /// a computer, this build has no relay, or the relay does nothing for this
    /// device.
    pub fn shown(self) -> Result<Option<Relay>, DbError> {
        let Self { route, serving, serving_until, vouch, vouch_until, vouch_next, turned_on } =
            self;
        if let Some(turned_on) = turned_on {
            let computer = match turned_on {
                true => at_relay(serving, time(serving_until)?)?,
                false => ComputerAtRelay::Off,
            };
            return Ok(Some(Relay::Computer(computer)));
        }
        let vouch = match vouch.and_then(standing) {
            Some(standing) => {
                Some(PhoneVouch { standing, until: time(vouch_until)?, next: time(vouch_next)? })
            }
            None => None,
        };
        let carries_connection = route == Some(ComputerRoute::Relay);
        let device = DeviceAtRelay { carries_connection, vouch };
        Ok((carries_connection || vouch.is_some()).then_some(Relay::Device(device)))
    }
}

fn time(stored: Option<i64>) -> Result<Option<SystemTime>, DbError> {
    Ok(stored.map(coven::stored_time).transpose()?)
}

/// The computer while its person has the relay on. coven has no standing for it
/// while the computer doesn't serve, and says off until it took the switch.
fn at_relay(
    serving: Option<RelayServing>,
    until: Option<SystemTime>,
) -> Result<ComputerAtRelay, DbError> {
    let Some(serving) = serving else { return Ok(ComputerAtRelay::NotConnected) };
    Ok(match serving {
        RelayServing::Open => ComputerAtRelay::Running,
        RelayServing::NoVouch => ComputerAtRelay::WaitingForVouch,
        // coven's table has a time with each limit.
        RelayServing::OverLimit => {
            ComputerAtRelay::OverLimit { until: until.ok_or(coven::DbError::DamagedDatabase)? }
        }
        RelayServing::Blocked => ComputerAtRelay::Blocked,
        RelayServing::Off | RelayServing::Connecting => ComputerAtRelay::Connecting,
        RelayServing::Unreachable | RelayServing::Replaced | RelayServing::Fault => {
            ComputerAtRelay::NotConnected
        }
    })
}

/// How the phone stands, while the computer has the relay on.
fn standing(vouch: RelayVouch) -> Option<VouchStanding> {
    Some(match vouch {
        RelayVouch::Off => return None,
        RelayVouch::Asking => VouchStanding::Asking,
        RelayVouch::Valid => VouchStanding::Vouches,
        RelayVouch::Unanswered | RelayVouch::TooManyRequests | RelayVouch::Fault => {
            VouchStanding::NoAnswer
        }
        RelayVouch::TooManyComputers => VouchStanding::TooManyComputers,
        RelayVouch::NeedsConnection => VouchStanding::NeedsConnection,
        RelayVouch::CannotAttest | RelayVouch::Revoked => VouchStanding::CannotAttest,
    })
}

// coven's own name for how this computer stands with the relay.
coven::read!(
    ServingAtRelay { relay_serving: Option<coven::RelayServing> },
    r#"
    SELECT status.relay_serving FROM coven_sync_status AS status
"#
);

const TABLE: &str = "sync_relay";
const SINGLETON: Value = Value::Integer(1);

impl SyncStatus {
    /// Say whether the person has the relay on for the library that this
    /// computer keeps: none while the library is elsewhere, and in a build
    /// that has no relay.
    pub async fn record_relay(&self, relay: Option<RelaySwitch>) -> Result<(), DbError> {
        self.store
            .change_host_tables(move |rows| match relay {
                Some(switch) => {
                    let on = Value::Integer((switch == RelaySwitch::On).into());
                    rows.put(TABLE, vec![SINGLETON, on]);
                }
                None => rows.delete(TABLE, &[SINGLETON]),
            })
            .await
    }

    /// Follow how this computer stands with the relay, by coven's own names.
    /// The log has these, and [`Relay`] is what a person sees.
    pub fn follow_serving_at_relay(&self) -> coven::LiveQuery<Option<RelayServing>, DbError> {
        self.store
            .subscribe_optional(ServingAtRelayParams {})
            .process(|row| Ok(row.and_then(|row| row.relay_serving)))
    }
}

#[cfg(test)]
#[path = "relay_tests.rs"]
mod tests;
