import AppKit
import BaeKit
import SwiftUI

@testable import AlbumGrid
@testable import MacComponents
@testable import MacServices
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// `MacLibraryHeading`, one shot for each row of its preview: the
    /// library's heading view at a collapse.
    public static let macLibraryHeadingScenes: [ShotScene] = [
        libraryHeading(
            "mac.component.library-heading.controls",
            collapse: 1,
            store: UiStore(),
            content: .full(
                back: nil,
                // The preview's slot, as wide as its words: the heading
                // holds the sort controls as children it does not own.
                controls: AnyView(PreviewSlot("Group and sort").fixedSize())
            )
        ),
        // At the top of its list and scrolled.
        libraryHeading(
            "mac.component.library-heading.top",
            collapse: 0,
            store: UiStore(),
            content: modeAlone
        ),
        libraryHeading(
            "mac.component.library-heading.scrolled",
            collapse: 1,
            store: UiStore(),
            content: modeAlone
        ),
        // Back beside a list, before the view's name.
        libraryHeading(
            "mac.component.library-heading.back-beside-a-list",
            collapse: 1,
            store: artistsStore(),
            content: .full(
                back: .init(
                    id: "artists",
                    view: AnyView(
                        MacBackButton(backTitle: "Artists", onBack: {})
                    )
                ),
                controls: AnyView(EmptyView())
            )
        ),
        // Back alone, over a page opened in place.
        libraryHeading(
            "mac.component.library-heading.back-alone",
            collapse: 1,
            store: UiStore(),
            content: .backAlone(
                .init(
                    id: "album",
                    view: AnyView(
                        MacBackButton(backTitle: "Low Tide Hours", onBack: {})
                    )
                )
            )
        ),
    ]

    /// The view's name with no Back and no controls.
    @MainActor
    private static var modeAlone: MacLibraryHeadingContent {
        .full(back: nil, controls: AnyView(EmptyView()))
    }

    @MainActor
    private static func artistsStore() -> UiStore {
        let store = UiStore()
        store.setLibraryBrowserMode(.artists)
        return store
    }

    /// The heading showing `content` at `collapse`, its view name read from
    /// `store`. The heading hosts what it shows apart from this tree, so the
    /// store reaches it as the window's host installs the app's stores.
    private static func libraryHeading(
        _ id: String,
        collapse: CGFloat,
        store: @autoclosure @escaping @MainActor () -> UiStore,
        content:
            @autoclosure @escaping @MainActor () -> MacLibraryHeadingContent
    ) -> ShotScene {
        component(id, width: 580, height: 110) {
            let store = store()
            HeadingAtCollapse(collapse: collapse, content: content())
                .layerEnvironment { $0.environment(store) }
        }
    }
}

/// The library's heading view at a fixed collapse.
struct HeadingAtCollapse: NSViewRepresentable {
    let collapse: CGFloat
    let content: MacLibraryHeadingContent

    func makeNSView(context: Context) -> MacLibraryHeading {
        MacLibraryHeading()
    }

    func updateNSView(_ view: MacLibraryHeading, context: Context) {
        view.show(content, hosted: context.environment.hostedEnvironment)
        view.collapse = collapse
    }

    func sizeThatFits(
        _ proposal: ProposedViewSize,
        nsView: MacLibraryHeading,
        context: Context
    ) -> CGSize? {
        guard let width = proposal.width else { return nil }
        return CGSize(width: width, height: nsView.height(collapse: collapse))
    }
}
