use bae_gpui_bae_kit::LibraryHome;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsPage {
    Appearance,
    Library,
    Playback,
    Transfers,
    Storage,
    Import,
    SaveAs,
    Subsonic,
    Automation,
    About,
}

impl SettingsPage {
    pub const ORDER: [Self; 10] = [
        Self::Appearance,
        Self::Library,
        Self::Playback,
        Self::Transfers,
        Self::Storage,
        Self::Import,
        Self::SaveAs,
        Self::Subsonic,
        Self::Automation,
        Self::About,
    ];

    /// The pages of a library kept in `home`, in the sidebar's order. A library that this computer
    /// keeps moves no album to or from storage, so it has no Transfers.
    pub fn pages(home: &LibraryHome) -> Vec<Self> {
        let kept_here = *home == LibraryHome::ThisComputer;
        Self::ORDER.into_iter().filter(|page| !(kept_here && *page == Self::Transfers)).collect()
    }
}

pub struct SettingsNavigation {
    selected_page: SettingsPage,
}

/// Settings opens on Appearance.
impl Default for SettingsNavigation {
    fn default() -> Self {
        Self { selected_page: SettingsPage::Appearance }
    }
}

impl SettingsNavigation {
    pub fn selected_page(&self) -> SettingsPage {
        self.selected_page
    }

    pub fn select(&mut self, page: SettingsPage) {
        self.selected_page = page;
    }

    /// Chooses the page `step` pages down `pages`, the sidebar's list, stopping at its ends.
    pub fn step(&mut self, step: isize, pages: &[SettingsPage]) {
        let index = pages
            .iter()
            .position(|page| *page == self.selected_page)
            .expect("The sidebar lists the selected Settings page");
        self.selected_page = pages[index.saturating_add_signed(step).min(pages.len() - 1)];
    }
}
