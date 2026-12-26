import BaeKit
import BaeKitViews
import IosComponents
import SwiftUI

/// About: bae's logo, 96 points wide, over the version installed, then the
/// notice about Discogs' API.
struct IosSettingsAbout: View {
    @CountsBody(IosSettingsAbout.self)
    private var countsBody

    let back: Text

    /// The logo's width, as the board draws it.
    private static var logo: CGFloat { 96 }

    var body: some View {
        IosScreen(Text("About"), back: back) {
            ScrollView {
                VStack(spacing: 0) {
                    Logo(size: Self.logo, bob: true, glow: false)
                        .frame(maxWidth: .infinity)
                        .padding(.top, ThemeSpace.page)
                        .padding(.bottom, ThemeSpace.edge)
                    IosSection(note: Text(verbatim: bridgeDiscogsApiNotice())) {
                        IosList {
                            IosRow(Text("Version"), value: Text(verbatim: AppVersion.shown))
                        }
                    }
                }
            }
        }
        .countsLayout(countsBody)
    }
}
