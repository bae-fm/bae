//! What a CUE sheet describes, and why an audio file can't back it.

use bae_bridge_shared::{
    bridge_sheet_binding_offer_key, bridge_sheet_refused_codec_key, BridgeSheetBindingOffer,
    BridgeSheetBound,
};

use super::BridgeText;
use crate::strings::{Argument, Strings};

impl BridgeText for BridgeSheetBound {
    fn text(&self, strings: &Strings) -> String {
        match self {
            Self::Describes { container } => container.name.clone(),
            Self::DescribesFiles { audio_file_count } => {
                text!(strings, Core, "ui.import.sheet.audio_files", *audio_file_count).into_owned()
            }
            Self::Unresolved { requested } if requested.is_empty() => {
                text!(strings, Core, "ui.import.sheet.describes_nothing").into_owned()
            }
            Self::Unresolved { requested } => {
                let names = strings.list().format_to_string(requested.iter().map(String::as_str));
                text!(strings, Core, "ui.import.sheet.asked_for", &names).into_owned()
            }
            Self::RefusedCodec { codec } => strings
                .core(&bridge_sheet_refused_codec_key(), &[("codec", Argument::text(codec))])
                .into_owned(),
            Self::RefusedTiming => {
                text!(strings, Core, "core.import.sheet.refused_timing").into_owned()
            }
        }
    }
}

pub trait SheetRefusalWords {
    /// Why the file can't back the sheet; `None` when it can.
    fn refusal_line(&self, strings: &Strings) -> Option<String>;
}

impl SheetRefusalWords for BridgeSheetBindingOffer {
    fn refusal_line(&self, strings: &Strings) -> Option<String> {
        let key = bridge_sheet_binding_offer_key(self.clone())?;
        let line = match self {
            Self::RefusedCodec { codec } => strings.core(&key, &[("codec", Argument::text(codec))]),
            Self::Offered | Self::RefusedTiming | Self::RefusedUnreadable => {
                strings.core(&key, &[])
            }
        };
        Some(line.into_owned())
    }
}
