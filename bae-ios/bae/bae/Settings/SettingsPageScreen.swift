import SwiftUI

/// The Settings page `page` names, with Back to Settings.
struct SettingsPageScreen: View {
    let page: SettingsPage
    let back: Text

    var body: some View {
        switch page {
        case .appearance: AppearanceSettingsScreen(back: back)
        case .library: LibrarySettingsScreen(back: back)
        case .playback: PlaybackSettingsScreen(back: back)
        case .transfers: TransfersScreen(back: back)
        case .storage: StorageScreen(back: back)
        case .about: AboutScreen(back: back)
        }
    }
}
