import BaeKit
import BaeKitViews
import SwiftUI

/// The notice Discogs' terms require next to data taken from Discogs: the
/// words the terms give, as one link to the Discogs page that has the data,
/// in from the screen's edge as the rows around it are.
public struct IosDiscogsDataNotice: View {
    @CountsBody(IosDiscogsDataNotice.self)
    private var countsBody

    @Environment(\.openURL)
    private var openURL

    let page: URL

    public init(
        page: URL
    ) {
        self.page = page
    }

    public var body: some View {
        Button {
            openURL(page)
        } label: {
            Text(verbatim: bridgeDiscogsDataNotice())
                .themeText(.detail)
                .foregroundStyle(Theme.textSecondary)
                .multilineTextAlignment(.leading)
                // The press area is as tall as a control and takes no layout,
                // so the words keep their place.
                .overlay {
                    Color.clear
                        .frame(minHeight: ThemeSize.hitTarget)
                        .contentShape(.rect)
                }
        }
        .buttonStyle(.plain)
        .accessibilityRemoveTraits(.isButton)
        .accessibilityAddTraits(.isLink)
        .padding(.top, ThemeSpace.compact)
        .padding(.horizontal, ThemeSpace.edge)
        .countsLayout(countsBody)
    }
}
