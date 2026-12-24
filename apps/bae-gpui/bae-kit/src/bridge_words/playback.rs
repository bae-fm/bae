use std::time::SystemTime;

use bae_bridge_playback::{BridgeNowPlayingDisplay, BridgeSidePausePrompt};
use bae_bridge_shared::{
    bridge_side_pause_keep_pausing_key, bridge_side_pause_title_key, BridgeCountdown,
    BridgeDurationClock, BridgeSidePauseCountdown,
};

use crate::{
    strings::{Argument, Strings},
    BridgeConfig,
};

use super::BridgeText;

impl BridgeText for BridgeDurationClock {
    fn text(&self, strings: &Strings) -> String {
        strings.desktop_duration(*self)
    }
}

impl BridgeText for BridgeNowPlayingDisplay {
    fn text(&self, strings: &Strings) -> String {
        match self {
            Self::Library { track } => track.display.title.clone(),
            Self::Removed => text!(strings, Core, "core.playback.removed_track").into_owned(),
        }
    }
}

pub const SIDE_PAUSE_CHOICES: [(BridgeSidePauseCountdown, Option<u64>); 6] = [
    (BridgeSidePauseCountdown::Off, None),
    (BridgeSidePauseCountdown::Seconds5, Some(5)),
    (BridgeSidePauseCountdown::Seconds15, Some(15)),
    (BridgeSidePauseCountdown::Seconds30, Some(30)),
    (BridgeSidePauseCountdown::Seconds45, Some(45)),
    (BridgeSidePauseCountdown::Seconds60, Some(60)),
];

pub fn side_pause_countdown_enabled(config: &BridgeConfig) -> bool {
    config.pause_between_sides
}

impl BridgeText for BridgeSidePauseCountdown {
    fn text(&self, strings: &Strings) -> String {
        let (_, seconds) = SIDE_PAUSE_CHOICES
            .iter()
            .find(|(choice, _)| choice == self)
            .expect("each side pause choice has a label");
        match seconds {
            Some(seconds) => {
                text!(strings, Localizable, "After %@", strings.wait_duration(*seconds))
            }
            None => text!(strings, Localizable, "Never"),
        }
        .into_owned()
    }
}

pub trait SidePauseWords {
    fn title(&self, strings: &Strings) -> String;
    fn keep_pausing(&self, strings: &Strings) -> String;
}

impl SidePauseWords for BridgeSidePausePrompt {
    fn title(&self, strings: &Strings) -> String {
        let heading = self.ended.text(strings);
        strings
            .core(
                &bridge_side_pause_title_key(self.ended.clone()),
                &[("heading", Argument::Text(&heading))],
            )
            .into_owned()
    }

    fn keep_pausing(&self, strings: &Strings) -> String {
        strings.core(&bridge_side_pause_keep_pausing_key(self.ended.clone()), &[]).into_owned()
    }
}

pub trait CountdownWords {
    fn seconds_left(&self, now: SystemTime) -> u64;
    fn line(&self, now: SystemTime, strings: &Strings) -> String;
    fn line_with_seconds(&self, seconds: u64, strings: &Strings) -> String;
    /// The lines to size a countdown from `seconds` by: in a tabular font, the widest of them is
    /// as wide as the widest line with up to that many seconds left.
    fn lines_to_measure(&self, seconds: u64, strings: &Strings) -> Vec<String>;
}

impl CountdownWords for BridgeCountdown {
    fn seconds_left(&self, now: SystemTime) -> u64 {
        self.until
            .duration_since(now)
            .map_or(0, |left| left.as_secs().saturating_add(u64::from(left.subsec_nanos() != 0)))
    }

    fn line(&self, now: SystemTime, strings: &Strings) -> String {
        self.line_with_seconds(self.seconds_left(now), strings)
    }

    fn line_with_seconds(&self, seconds: u64, strings: &Strings) -> String {
        strings.core(&self.key, &[("seconds", Argument::Number(seconds.into()))]).into_owned()
    }

    fn lines_to_measure(&self, seconds: u64, strings: &Strings) -> Vec<String> {
        let numbers = strings.numbers_to_measure(seconds).into_iter();
        numbers.map(|number| self.line_with_seconds(number, strings)).collect()
    }
}
