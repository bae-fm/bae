use gpui::{
    canvas, App, Context, Entity, Font, Hsla, IntoElement, Pixels, Render, SharedString,
    StyleRefinement, Styled, TextAlign, Window,
};
use std::rc::Rc;

use bae_gpui_bae_kit::{
    bridge_words::{BridgeText, ShownText},
    diagnostics::AppBug,
    strings::Strings,
    BridgeDurationClock,
};

use crate::{line_width, shaped_line, KeptMeasure};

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
    width: KeptMeasure<Pixels>,
    report_bug: Rc<dyn Fn(AppBug)>,
    clock_text: ShownText<BridgeDurationClock>,
}

impl TickingLabel {
    pub fn new(
        widest: SharedString,
        font: Font,
        size: Pixels,
        height: Pixels,
        color: Hsla,
        align: TextAlign,
        report_bug: impl Fn(AppBug) + 'static,
    ) -> Self {
        Self {
            text: SharedString::default(),
            font,
            widest: vec![widest],
            size,
            height,
            color,
            align,
            width: KeptMeasure::default(),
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
            (self.report_bug)("The ticking label lost its font".into());
            return;
        };
        if self.widest != [widest.clone()] || self.font != font {
            self.widest = vec![widest];
            self.font = font;
            self.width.clear();
            cx.notify();
        }
    }

    /// The words the label shows.
    pub fn text(&self) -> &SharedString {
        &self.text
    }

    /// The label's width, that of the widest words it can show.
    pub fn width(&mut self, window: &Window) -> Pixels {
        if let Some(width) = self.width.get(window) {
            return width;
        }
        let width = self
            .widest
            .iter()
            .map(|words| line_width(words.clone(), self.font.clone(), self.size, window))
            .fold(Pixels::ZERO, Pixels::max);
        self.width.keep(width, window);
        width
    }
}

impl Render for TickingLabel {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        crate::view_work_counter::ViewWorkCounter::render(window, cx);
        let width = self.width(window);
        let line = shaped_line(self.text.clone(), self.font.clone(), self.size, self.color, window);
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
                        report_bug(AppBug::with_local_detail(
                            "The ticking label could not paint its text",
                            error,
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
