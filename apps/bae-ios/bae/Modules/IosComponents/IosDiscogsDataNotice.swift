import BaeKit
import BaeKitViews
import SwiftUI

/// The notice Discogs' terms require next to data taken from Discogs: the
/// words the terms give, as one link to the Discogs page that has the data,
/// `inset` in from each side as the rows around it are: the screen's edge
/// unless the caller's block already stands in from it. Without a `page` it
/// keeps its line and shows nothing, so that what is around it stays where it
/// is.
public struct IosDiscogsDataNotice: View {
    @CountsBody(IosDiscogsDataNotice.self)
    private var countsBody

    @Environment(\.openURL)
    private var openURL

    let page: URL?
    /// Whether the notice is on the lightbox's dark ground.
    private let onStage: Bool
    private let inset: CGFloat

    public init(
        page: URL?,
        onStage: Bool = false,
        inset: CGFloat = ThemeSpace.edge
    ) {
        self.page = page
        self.onStage = onStage
        self.inset = inset
    }

    public var body: some View {
        Button {
            if let page { openURL(page) }
        } label: {
            Text(verbatim: bridgeDiscogsDataNotice())
                .themeText(.detail)
                .foregroundStyle(onStage ? Theme.onFillSecondary : Theme.textSecondary)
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
        .padding(.horizontal, inset)
        .opacity(page == nil ? 0 : 1)
        .disabled(page == nil)
        .allowsHitTesting(page != nil)
        .accessibilityHidden(page == nil)
        .countsLayout(countsBody)
    }
}
