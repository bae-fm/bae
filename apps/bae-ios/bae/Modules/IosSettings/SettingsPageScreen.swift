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
            case .appearance: IosSettingsAppearance(back: back)
            case .library: IosSettingsLibrary(back: back)
            case .playback: IosSettingsPlayback(back: back)
            case .transfers: IosSettingsTransfers(back: back)
            case .storage: IosSettingsStorage(back: back)
            case .about: IosSettingsAbout(back: back)
            }
        }
        .countsLayout(countsBody)
    }
}
