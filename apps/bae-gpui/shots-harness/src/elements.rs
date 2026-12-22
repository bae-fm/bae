use bae_gpui_bae_kit_views::shot_elements::{Paint, PaintedElement, Role};
use gpui::{Bounds, Pixels, Rgba};
use serde::Serialize;

use crate::BoardSize;

#[derive(Default)]
pub(crate) struct Frame {
    pub(crate) paints: usize,
    elements: Vec<PaintedElement>,
    clips: Vec<Bounds<Pixels>>,
    overlays: Vec<(usize, Bounds<Pixels>)>,
}

impl Frame {
    pub(crate) fn observe(&mut self, paint: Paint) -> Option<usize> {
        match paint {
            Paint::Frame => self.paints += 1,
            Paint::Element(element) => {
                let index = self.elements.len();
                self.elements.push(element);
                return Some(index);
            }
            Paint::ScrollClip(bounds) => self.clips.push(bounds),
            Paint::OpaqueOverlay(bounds) => self.overlays.push((self.elements.len(), bounds)),
        }
        None
    }

    pub(crate) fn encode(
        &self,
        board: &str,
        size: BoardSize,
        scale: f32,
        rem_size: Pixels,
    ) -> serde_json::Result<Vec<u8>> {
        let mut elements: Vec<Element<'_>> = Vec::new();
        let mut parents = Vec::new();
        for (index, painted) in self.elements.iter().enumerate() {
            let parent = painted.parent.and_then(|parent| parents[parent]);
            if self.overlays.iter().any(|(first_above, bounds)| {
                index < *first_above && bounds.intersect(&painted.bounds) == painted.bounds
            }) {
                parents.push(parent);
                continue;
            }
            parents.push(Some(elements.len()));
            let semantics = &painted.semantics;
            elements.push(Element {
                role: role_word(semantics.role),
                native: semantics.native,
                label: semantics.label.as_deref(),
                value: semantics.value.as_deref(),
                placeholder: semantics.placeholder.as_deref(),
                enabled: semantics.enabled,
                selected: semantics.selected,
                focused: semantics.focused,
                selection: semantics.selection.as_deref(),
                text: semantics.text.as_ref().map(|style| Text {
                    size: f32::from(style.font_size.to_pixels(rem_size)),
                    weight: style.font_weight.0.round() as u32,
                    family: style.font_family.as_ref(),
                    color: srgb(style.color.into()),
                }),
                bounds: painted.bounds.into(),
                parent,
            });
        }
        serde_json::to_vec(&ElementList {
            board,
            platform: "gpui",
            size: LogicalSize { width: size.width, height: size.height },
            scale,
            elements,
            clips: self.clips.iter().copied().map(Rect::from).collect(),
        })
    }
}

#[derive(Serialize)]
struct ElementList<'a> {
    board: &'a str,
    platform: &'static str,
    size: LogicalSize,
    scale: f32,
    elements: Vec<Element<'a>>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    clips: Vec<Rect>,
}

#[derive(Serialize)]
struct LogicalSize {
    width: f32,
    height: f32,
}

#[derive(Serialize)]
struct Rect {
    x: f32,
    y: f32,
    width: f32,
    height: f32,
}

impl From<Bounds<Pixels>> for Rect {
    fn from(bounds: Bounds<Pixels>) -> Self {
        Self {
            x: bounds.origin.x.into(),
            y: bounds.origin.y.into(),
            width: bounds.size.width.into(),
            height: bounds.size.height.into(),
        }
    }
}

#[derive(Serialize)]
struct Element<'a> {
    role: &'static str,
    native: &'static str,
    label: Option<&'a str>,
    value: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    placeholder: Option<&'a str>,
    bounds: Rect,
    enabled: bool,
    selected: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    focused: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    selection: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    text: Option<Text<'a>>,
    parent: Option<usize>,
}

#[derive(Serialize)]
struct Text<'a> {
    size: f32,
    weight: u32,
    family: &'a str,
    color: String,
}

fn srgb(color: Rgba) -> String {
    let byte = |channel: f32| (channel.clamp(0., 1.) * 255.).round() as u8;
    format!("#{:02X}{:02X}{:02X}{:02X}", byte(color.r), byte(color.g), byte(color.b), byte(color.a))
}

fn role_word(role: Role) -> &'static str {
    match role {
        Role::Text => "text",
        Role::Button => "button",
        Role::Toggle => "toggle",
        Role::Radio => "radio",
        Role::Field => "field",
        Role::Popup => "popup",
        Role::Tab => "tab",
        Role::Link => "link",
        Role::Image => "image",
        Role::Slider => "slider",
        Role::Progress => "progress",
        Role::Stepper => "stepper",
        Role::Other => "other",
    }
}
