use std::rc::Rc;

use bae_gpui_album_tracks::GpuiTrackCreditsFace;
use bae_gpui_bae_kit::{
    BridgeCreditRole, BridgeCreditsSection, BridgeDetailsCredit, BridgeDetailsWork, BridgeNameLink,
    BridgePeopleLine, BridgePersonLink, BridgeTermLabel, BridgeTrackCredits, BridgeWorksHeading,
};
use bae_gpui_bae_kit_views::{GpuiPopover, PopoverArrow};
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{div, px, AnyElement, App, IntoElement, ParentElement, Styled, Window};

use crate::scenes::{component, ComponentDraw};

pub(super) const SCENES: [Scene<ComponentDraw>; 2] = [
    component("gpui.component.track-credits.work-musicians-and-production", |window, cx| {
        under_control(true, window, cx)
    }),
    component("gpui.component.track-credits.no-work", |window, cx| {
        under_control(false, window, cx)
    }),
];

fn under_control(work: bool, window: &mut Window, cx: &mut App) -> AnyElement {
    let look = BaeShotLook::COMPONENT;
    let face = GpuiTrackCreditsFace {
        credits: &credits(work),
        open_link: Rc::new(|_, _, _| {}),
        open_work: Rc::new(|_, _, _| {}),
        theme: look.theme(),
    };
    let popover = GpuiPopover {
        theme: look.theme(),
        width: px(420.),
        flush: false,
        arrow: PopoverArrow::FromRight { above_control: false, distance: px(40.) },
        content: face.element(&look.strings(), window, cx),
    };
    div()
        .relative()
        .w_full()
        .h(px(520.))
        .bg(look.theme().surfaces().elevated)
        .child(div().absolute().top(px(10.)).right_0().child(popover))
        .into_any_element()
}

fn credits(work: bool) -> BridgeTrackCredits {
    let works = BridgeCreditsSection::Works {
        heading: BridgeWorksHeading::Work,
        works: vec![BridgeDetailsWork {
            work_id: "work".into(),
            title: "Low Tide Suite: I. Ebb".into(),
            depth: 0,
            page_work_id: "work".into(),
            composers: Some(BridgePeopleLine { people: vec![name("Ada Lindqvist")] }),
            tracks: None,
        }],
    };
    let musicians = BridgeCreditsSection::Musicians {
        credits: vec![
            credit("Juno Vale", "Piano"),
            credit("Tomas Reye", "Double bass"),
            credit("Northlight String Quartet", "Strings"),
        ],
    };
    let production = BridgeCreditsSection::Production {
        credits: vec![
            credit("Ines Varga", "Producer"),
            credit("Pell Marsh", "Engineer"),
            credit("Pell Marsh", "Mixer"),
            credit("Leo Brandt", "Mastering"),
        ],
    };
    BridgeTrackCredits {
        track_id: "track".into(),
        title: "Low Tide Hours".into(),
        position_text: "4".into(),
        sections: work.then_some(works).into_iter().chain([musicians, production]).collect(),
    }
}

fn credit(person: &str, role: &str) -> BridgeDetailsCredit {
    BridgeDetailsCredit {
        role: BridgeCreditRole {
            role: BridgeTermLabel::Verbatim { text: role.into() },
            qualifiers: Vec::new(),
        },
        people: vec![name(person)],
        picture: None,
        tracks: None,
    }
}

fn name(name: &str) -> BridgeNameLink {
    BridgeNameLink {
        name: name.into(),
        link: BridgePersonLink::Artist { id: name.into() },
        picture: None,
    }
}
