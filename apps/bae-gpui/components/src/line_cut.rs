use gpui::TextOverflow;

/// Where a one-line label omits text when it runs out of space.
#[derive(Clone, Copy)]
pub enum LineCut {
    FileName,
    Prose,
}

impl LineCut {
    pub fn overflow(self) -> TextOverflow {
        match self {
            Self::FileName => TextOverflow::TruncateMiddle("…".into()),
            Self::Prose => TextOverflow::Truncate("…".into()),
        }
    }
}
