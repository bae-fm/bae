use gpui::{
    canvas, App, Context, Entity, Font, Hsla, IntoElement, Pixels, Render, SharedString,
    StyleRefinement, Styled, TextAlign, TextRun, Window,
};
use std::rc::Rc;

use bae_gpui_bae_kit::{
    bridge_words::{BridgeText, ShownText},
    strings::Strings,
    BridgeDurationClock,
};

use crate::line_width;

/// Shapes each value within a box sized by separate samples.
pub struct TickingLabel {
    text: SharedString,
    font: Font,
    /// The words the label can show at their widest.
    widest: Vec<SharedString>,
    size: Pixels,
    height: Pixels,
    color: Hsla,
    align: TextAlign,
    width: Option<MeasuredWidth>,
    report_bug: Rc<dyn Fn(&str)>,
    clock_text: ShownText<BridgeDurationClock>,
}

/// A label's width at a window's scale, whose device pixels it was rounded up to.
#[derive(Clone, Copy)]
struct MeasuredWidth {
    width: Pixels,
    scale: f32,
}

impl TickingLabel {
    pub fn new(
        widest: SharedString,
        font: Font,
        size: Pixels,
        height: Pixels,
        color: Hsla,
        align: TextAlign,
        report_bug: impl Fn(&str) + 'static,
    ) -> Self {
        Self {
            text: SharedString::default(),
            font,
            widest: vec![widest],
            size,
            height,
            color,
            align,
            width: None,
            report_bug: Rc::new(report_bug),
            clock_text: ShownText::default(),
        }
    }

    /// Sizes the label by the widest of `words`, for words of which no one is
    /// the widest in every language.
    pub fn sized_by(mut self, words: Vec<SharedString>) -> Self {
        self.widest = words;
        self
    }

    /// The label as a cached view at its own size, so that a draw of the window renders it
    /// only when it changed.
    pub fn cached(label: &Entity<Self>, window: &Window, cx: &mut App) -> impl IntoElement {
        let (width, height) = label.update(cx, |label, _| (label.width(window), label.height));
        label.clone().cached(StyleRefinement::default().flex_none().w(width).h(height))
    }

    pub fn set_color(&mut self, color: Hsla, cx: &mut Context<Self>) {
        if self.color != color {
            self.color = color;
            cx.notify();
        }
    }

    pub fn show(&mut self, text: SharedString, cx: &mut Context<Self>) {
        if self.text != text {
            self.text = text;
            cx.notify();
        }
    }

    pub fn show_clock(
        &mut self,
        clock: Option<BridgeDurationClock>,
        strings: &Entity<Strings>,
        cx: &mut Context<Self>,
    ) {
        let text = self.clock_text.text(clock, strings.read(cx), BridgeText::text);
        if self.text.as_ref() != text {
            let text = SharedString::from(text.to_owned());
            self.show(text, cx);
        }
    }

    pub fn measure(&mut self, widest: SharedString, font: Option<Font>, cx: &mut Context<Self>) {
        let Some(font) = font else {
            (self.report_bug)("The ticking label lost its font");
            return;
        };
        if self.widest != [widest.clone()] || self.font != font {
            self.widest = vec![widest];
            self.font = font;
            self.width = None;
            cx.notify();
        }
    }

    /// The words the label shows.
    pub fn text(&self) -> &SharedString {
        &self.text
    }

    /// The label's width, that of the widest words it can show.
    pub fn width(&mut self, window: &Window) -> Pixels {
        let scale = window.scale_factor();
        if let Some(measured) = self.width.filter(|measured| measured.scale == scale) {
            return measured.width;
        }
        let width = self
            .widest
            .iter()
            .map(|words| line_width(words.clone(), self.font.clone(), self.size, window))
            .fold(Pixels::ZERO, Pixels::max);
        self.width = Some(MeasuredWidth { width, scale });
        width
    }

    fn run(&self, text: &SharedString) -> TextRun {
        TextRun {
            len: text.len(),
            font: self.font.clone(),
            color: self.color,
            ..TextRun::default()
        }
    }
}

impl Render for TickingLabel {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        crate::view_work_counter::ViewWorkCounter::render(window, cx);
        let width = self.width(window);
        let text_system = window.text_system();
        let line =
            text_system.shape_line(self.text.clone(), self.size, &[self.run(&self.text)], None);
        let height = self.height;
        let align = self.align;
        let report_bug = self.report_bug.clone();
        canvas(
            |_, _, _| {},
            move |bounds, (), window, cx| {
                window.with_content_mask(Some(gpui::ContentMask { bounds }), |window| {
                    if let Err(error) =
                        line.paint(bounds.origin, height, align, Some(width), window, cx)
                    {
                        report_bug(&format!(
                            "The ticking label could not paint its text ({error})"
                        ));
                    }
                });
            },
        )
        .w(width)
        .h(height)
        .flex_none()
    }
}
