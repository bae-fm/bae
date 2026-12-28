use bae_gpui_bae_kit::{BridgeCandidateStage, BridgeMetadataPresentation};
use gpui::Context;

/// Which section of the Find online page is open.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FindOnlineSection {
    /// Identification: the run's ledger and what it matched.
    Automatic,
    /// The typed search: its form and what it turned up.
    Search,
}

/// Every way the person, or a command they ran, moves the pane between the draft and the Find
/// online page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PaneMove {
    /// One section of the Find online page.
    Open(FindOnlineSection),
    /// The Find online page, on the section last open.
    FindOnline,
    /// The draft, as when a source the person picked lands in it.
    Draft,
}

/// Which query the typed search asks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SearchTab {
    General,
    CatalogNumber,
    Barcode,
}

/// The typed-search form: which query it asks and what the person typed into it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CandidateSearchState {
    pub artist: String,
    pub album: String,
    pub catalog_number: String,
    pub barcode: String,
    pub tab: SearchTab,
}

/// The empty form, which asks the general query.
impl Default for CandidateSearchState {
    fn default() -> Self {
        Self {
            artist: String::new(),
            album: String::new(),
            catalog_number: String::new(),
            barcode: String::new(),
            tab: SearchTab::General,
        }
    }
}

/// What the pane holds of a candidate while it shows it: where the person moved it and what
/// they typed in the search form. Only the screen has this state, so showing another candidate
/// forgets it.
#[derive(Debug)]
pub struct CandidatePaneState {
    /// The surface the person moved the pane to; none until they move it, while the pane
    /// stands where core says it opens.
    presentation: Option<BridgeMetadataPresentation>,
    section: FindOnlineSection,
    search: CandidateSearchState,
    /// Whether the releases that agreement set aside show beneath the offered ones.
    shows_set_aside: bool,
}

/// The state of a candidate the pane has just shown, whose Find online page opens on
/// identification.
impl Default for CandidatePaneState {
    fn default() -> Self {
        Self {
            presentation: None,
            section: FindOnlineSection::Automatic,
            search: CandidateSearchState::default(),
            shows_set_aside: false,
        }
    }
}

impl CandidatePaneState {
    /// The draft, or the Find online page, where the pane stands. `opens_on` is where core says
    /// it opens.
    pub fn presentation(
        &self,
        opens_on: Option<BridgeMetadataPresentation>,
    ) -> BridgeMetadataPresentation {
        self.presentation.or(opens_on).unwrap_or(BridgeMetadataPresentation::Draft)
    }

    /// Whether the pane stands on Find online for a candidate at `stage`, which only a candidate
    /// that is being drafted can.
    pub fn searching(&self, stage: &BridgeCandidateStage) -> bool {
        let BridgeCandidateStage::Drafting { opens_on, .. } = stage else { return false };
        self.presentation(Some(*opens_on)) == BridgeMetadataPresentation::FindOnline
    }

    /// The section of the Find online page last open, which stays while the draft shows.
    pub fn section(&self) -> FindOnlineSection {
        self.section
    }

    pub fn search(&self) -> &CandidateSearchState {
        &self.search
    }

    pub fn shows_set_aside(&self) -> bool {
        self.shows_set_aside
    }

    pub fn show_set_aside(&mut self, shown: bool, cx: &mut Context<Self>) {
        if self.shows_set_aside != shown {
            self.shows_set_aside = shown;
            cx.notify();
        }
    }

    /// Move the pane as `paneMove` says. A move that names no section leaves the one last
    /// opened.
    pub fn move_pane(&mut self, pane_move: PaneMove, cx: &mut Context<Self>) {
        let (presentation, section) = match pane_move {
            PaneMove::Open(section) => (BridgeMetadataPresentation::FindOnline, section),
            PaneMove::FindOnline => (BridgeMetadataPresentation::FindOnline, self.section),
            PaneMove::Draft => (BridgeMetadataPresentation::Draft, self.section),
        };
        if (self.presentation, self.section) != (Some(presentation), section) {
            self.presentation = Some(presentation);
            self.section = section;
            cx.notify();
        }
    }

    /// Keep the typed-search form as the person left it. A form equal to the kept one redraws
    /// nothing.
    pub fn commit_search(&mut self, search: CandidateSearchState, cx: &mut Context<Self>) {
        if self.search != search {
            self.search = search;
            cx.notify();
        }
    }
}
