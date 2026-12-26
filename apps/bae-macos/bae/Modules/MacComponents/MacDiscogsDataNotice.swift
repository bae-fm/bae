import BaeKit
import BaeKitViews
import SwiftUI

/// The notice Discogs' terms require next to data taken from Discogs: the
/// words the terms give, as one link to the Discogs page that has the data.
public struct MacDiscogsDataNotice: View {
    @CountsBody(MacDiscogsDataNotice.self)
    private var countsBody

    @Environment(\.openURL)
    private var openURL

    let page: URL
    private let drawsHover: Bool

    public init(
        page: URL,
        drawsHover: Bool = false
    ) {
        self.page = page
        self.drawsHover = drawsHover
    }

    public var body: some View {
        MacLinkText(
            text: bridgeDiscogsDataNotice(),
            tint: Theme.textSecondary,
            drawsHover: drawsHover
        ) {
            openURL(page)
        }
        .themeText(.detail)
        .multilineTextAlignment(.leading)
        .countsLayout(countsBody)
    }
}
