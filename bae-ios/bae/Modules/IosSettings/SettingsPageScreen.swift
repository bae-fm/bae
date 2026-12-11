import BaeKit
import BaeKitViews
import IosServices
import SwiftUI

/// The Settings page `page` names, with Back to Settings.
public struct SettingsPageScreen: View {
    @CountsBody(SettingsPageScreen.self)
    private var countsBody

    let page: SettingsPage
    let back: Text

    public init(
        page: SettingsPage,
        back: Text
    ) {
        self.page = page
        self.back = back
    }

    public var body: some View {
        Group {
            switch page {
            case .appearance: AppearanceSettingsScreen(back: back)
            case .library: LibrarySettingsScreen(back: back)
            case .playback: PlaybackSettingsScreen(back: back)
            case .transfers: TransfersScreen(back: back)
            case .storage: StorageScreen(back: back)
            case .about: AboutScreen(back: back)
            }
        }
        .countsLayout(countsBody)
    }
}
