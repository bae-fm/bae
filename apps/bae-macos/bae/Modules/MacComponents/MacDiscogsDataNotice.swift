import BaeKit
import BaeKitViews
import SwiftUI

/// The notice Discogs' terms require next to data taken from Discogs: the
/// words the terms give, as one link to the Discogs page that has the data.
/// Without a `page` it keeps its line and shows nothing, so that what is
/// around it stays where it is.
public struct MacDiscogsDataNotice: View {
    @CountsBody(MacDiscogsDataNotice.self)
    private var countsBody

    @Environment(\.openURL)
    private var openURL

    let page: URL?
    /// Whether the notice is on the lightbox's dark ground.
    private let onStage: Bool
    private let drawsHover: Bool

    public init(
        page: URL?,
        onStage: Bool = false,
        drawsHover: Bool = false
    ) {
        self.page = page
        self.onStage = onStage
        self.drawsHover = drawsHover
    }

    public var body: some View {
        MacLinkText(
            text: bridgeDiscogsDataNotice(),
            tint: onStage ? Theme.onFillSecondary : Theme.textSecondary,
            drawsHover: drawsHover
        ) {
            if let page { openURL(page) }
        }
        .themeText(.detail)
        .multilineTextAlignment(.leading)
        .opacity(page == nil ? 0 : 1)
        .disabled(page == nil)
        .allowsHitTesting(page != nil)
        .accessibilityHidden(page == nil)
        .countsLayout(countsBody)
    }
}
