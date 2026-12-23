//! Why one of a release's files is damaged.

use bae_bridge_shared::{bridge_audio_damage_key, BridgeMappingRole};

use crate::strings::Strings;

pub trait DamageWords {
    /// Why the file is damaged; `None` when it isn't.
    fn damage_line(&self, strings: &Strings) -> Option<String>;
}

impl DamageWords for BridgeMappingRole {
    fn damage_line(&self, strings: &Strings) -> Option<String> {
        match self {
            Self::DamagedImage => {
                Some(text!(strings, Core, "ui.import.mapping.damaged_image").into_owned())
            }
            Self::DamagedAudio { damage } => {
                Some(strings.core(&bridge_audio_damage_key(*damage), &[]).into_owned())
            }
            Self::Audio | Self::Document | Self::Image | Self::Other => None,
        }
    }
}
