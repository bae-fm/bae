use gpui::{
    canvas, Context, Font, Hsla, IntoElement, Pixels, Render, SharedString, Styled, TextAlign,
    TextRun, Window,
};
use std::rc::Rc;

use bae_gpui_bae_kit::{
    bridge_words::{BridgeText, ShownText},
    strings::Strings,
    BridgeDurationClock,
};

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
    width: Option<Pixels>,
    report_bug: Rc<dyn Fn(&str)>,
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

    pub fn show(&mut self, text: SharedString, cx: &mut Context<Self>) {
        if self.text != text {
            self.text = text;
            cx.notify();
        }
    }

    pub fn show_clock(
        &mut self,
        clock: Option<BridgeDurationClock>,
        strings: &Strings,
        cx: &mut Context<Self>,
    ) {
        let text = self.clock_text.text(clock, strings, BridgeText::text);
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
    fn render(
        &mut self,
        window: &mut Window,
        #[cfg_attr(not(debug_assertions), expect(unused_variables, reason = "counts debug work"))]
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        #[cfg(debug_assertions)]
        crate::view_work_counter::ViewWorkCounter::render(window, cx);
        let text_system = window.text_system();
        let width = match self.width {
            Some(width) => width,
            None => {
                let width = self
                    .widest
                    .iter()
                    .map(|words| {
                        text_system
                            .shape_line(words.clone(), self.size, &[self.run(words)], None)
                            .width()
                    })
                    .fold(Pixels::ZERO, Pixels::max)
                    .ceil();
                self.width = Some(width);
                width
            }
        };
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
