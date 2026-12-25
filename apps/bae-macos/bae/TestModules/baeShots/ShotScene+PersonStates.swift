import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import SwiftUI

@testable import ComponentShots
@testable import Fixtures
@testable import LibraryBrowse
@testable import LibraryKit
@testable import MacServices
@testable import ShotStaging
@testable import ShotsHarness

/// The person page's states: a band with its members, a link asked about,
/// the page's menu open, a page after a merge and a page scrolled.
extension ShotScene {
    static var personStateScenes: [ShotScene] {
        [
            ShotScene(
                id: "mac.library.person.band",
                size: CGSize(width: 1200, height: 1140),
                frame: .window(title: "bae", titleBar: .hidden)
            ) {
                personStateStage(.quartet, height: 1140)
            },
            ShotScene(
                id: "mac.library.person.link-ask",
                size: CGSize(width: 1200, height: 1140),
                frame: .window(title: "bae", titleBar: .hidden)
            ) {
                personStateStage(.juno, height: 1140) { window in
                    OverWindow.alert(
                        OpenLinkConfirmation.alert(for: askedLink) {},
                        over: window
                    )
                }
                .awaitingAlert()
            },
            ShotScene(
                id: "mac.library.person.menu",
                size: CGSize(width: 1200, height: 760),
                frame: .window(title: "bae", titleBar: .hidden)
            ) {
                // Its board draws no sections under the bio.
                personStateStage(.junoWithoutSections, height: 760) { window in
                    OverWindow.menu(
                        MacMenuInPlace({
                            MacLibraryPersonMenu(
                                reader: PersonPageReader(),
                                reads: PersonEditorReads(),
                                uiStore: UiStore()
                            )
                        }),
                        at: CGPoint(x: 1_058, y: 256),
                        over: window
                    )
                }
            },
            ShotScene(
                id: "mac.library.person.merged",
                // The page runs past the window, which fills the shots' free
                // area, as its board draws it.
                size: CGSize(width: 1200, height: 1170),
                frame: .window(title: "bae", titleBar: .hidden)
            ) {
                personStateStage(
                    .maraMerged,
                    height: 1170,
                    otherNames: [
                        BridgeOtherName(key: "mara-quil", name: "Mara Quil")
                    ]
                )
            },
            ShotScene(
                id: "mac.library.person.scrolled",
                size: CGSize(width: 1200, height: 760),
                frame: .window(title: "bae", titleBar: .hidden)
            ) {
                personStateStage(.juno, height: 760, scrolled: 500)
            },
        ]
    }

    /// The link the board asks about.
    private static var askedLink: BridgeWebLink {
        BridgeWebLink(
            url: "https://junovale.example/",
            site: .website,
            opensAtOnce: false
        )
    }

    /// `person`'s page in the Artists view, with what `over` draws over the
    /// window, and the page scrolled to `scrolled`.
    private static func personStateStage(
        _ person: BoardPerson,
        height: CGFloat,
        otherNames: [BridgeOtherName]? = nil,
        scrolled: CGFloat? = nil,
        over: (AnyView) -> some View = { $0 }
    ) -> ShotStage {
        let uiStore = UiStore()
        let asked = AskedReads()
        let backing = boardLibraryBacking(
            uiStore: uiStore,
            artists: person.list.map { artistSummary($0, albums: 1) },
            personReads: personPage(
                person,
                otherNames: otherNames,
                onAlbums: { asked.mark() }
            )
        )
        open(person, inPlace: false, in: uiStore, session: backing.session)
        let images = coverGalleryImages()
        let window = ShotScenes.libraryWindow(
            uiStore: uiStore,
            backing: backing,
            playbackStore: playingGlassWeather(),
            images: images,
            size: CGSize(width: 1200, height: height)
        )
        return ShotStage(
            over(AnyView(window)),
            images: images,
            isReady: {
                (backing.session.artists.list?.positionCount ?? 0) > 0
                    && (person.sections.isEmpty || asked.hasRows)
            },
            isDrawn: { host in
                scrolled.map { scrollPersonPage(in: host, to: $0) } ?? true
            }
        )
    }

    /// Scrolls the page under `host`, the widest of its scroll views, to
    /// `offset`, and returns whether it stands there.
    private static func scrollPersonPage(
        in host: NSView,
        to offset: CGFloat
    ) -> Bool {
        var views = [host]
        var scrollViews: [NSScrollView] = []
        while let view = views.popLast() {
            if let scrollView = view as? NSScrollView {
                scrollViews.append(scrollView)
            }
            views.append(contentsOf: view.subviews)
        }
        guard
            let page = scrollViews.max(by: {
                $0.frame.width < $1.frame.width
            })
        else { return false }
        let clip = page.contentView
        // A page shorter than the board's scroll stops at its end.
        let end = (page.documentView?.frame.height ?? 0) - clip.bounds.height
        let target = min(offset, max(0, end))
        guard abs(clip.bounds.origin.y - target) >= 0.5 else { return true }
        // The board shows the page at rest, after the overlay scroller fades.
        page.hasVerticalScroller = false
        clip.setBoundsOrigin(NSPoint(x: 0, y: target))
        page.reflectScrolledClipView(clip)
        return false
    }
}
