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

    pub fn step(&mut self, step: isize) {
        let pages = SettingsPage::ORDER;
        let index = pages
            .iter()
            .position(|page| *page == self.selected_page)
            .expect("The sidebar lists the selected Settings page");
        self.selected_page = pages[index.saturating_add_signed(step).min(pages.len() - 1)];
    }
}
