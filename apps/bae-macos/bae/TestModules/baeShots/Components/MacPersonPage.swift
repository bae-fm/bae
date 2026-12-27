import AppKit
import BaeKit
import BaeKitServices
import BaeKitViews
import SwiftUI

@testable import Fixtures
@testable import LibraryBrowse
@testable import MacComponents
@testable import MacServices
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// `MacPersonPage`, one shot for each row of its preview.
    public static let macPersonPageScenes: [ShotScene] = [
        personPageComponent(
            "mac.component.person-page.albums-and-a-role",
            previewPerson(sections: [
                BoardPerson.Section(
                    kind: .albums,
                    count: 2,
                    tiles: [
                        BoardPerson.Tile("Glass Weather", nil, 2003),
                        BoardPerson.Tile("Winter Kitchen", nil, 1998),
                    ]
                ),
                BoardPerson.Section(
                    kind: .role(
                        heading: .word("Piano"),
                        role: BridgePersonRoleKey(
                            role: "piano",
                            roleWords: nil
                        )
                    ),
                    count: 1,
                    tiles: [
                        BoardPerson.Tile("Low Tide Hours", "Mara Quill", 1992)
                    ]
                ),
            ]),
            height: 900,
            shows: "Low Tide Hours"
        ),
        personPageComponent(
            "mac.component.person-page.other-names",
            previewPerson(),
            otherNames: [BridgeOtherName(key: "j-vale", name: "J. Vale")],
            height: 420,
            shows: "Wikipedia"
        ),
        personPageComponent(
            "mac.component.person-page.discogs-notice",
            previewPerson(pictureFromDiscogs: true),
            height: 420,
            shows: "Data provided by Discogs."
        ),
        personPageComponent(
            "mac.component.person-page.members",
            previewPerson(
                sections: [
                    BoardPerson.Section(
                        kind: .memberOf,
                        count: 2,
                        members: [
                            BoardPerson.Member(
                                "Northlight String Quartet",
                                "Piano"
                            ),
                            BoardPerson.Member(
                                "The Low Hours",
                                "Voice and piano",
                                hasPicture: false
                            ),
                        ]
                    )
                ],
                membersFromDiscogs: true
            ),
            height: 560,
            shows: "The Low Hours"
        ),
        personPageComponent(
            "mac.component.person-page.no-picture",
            previewPerson(hasPicture: false),
            height: 420,
            shows: "Wikipedia"
        ),
        personPageComponent(
            "mac.component.person-page.menu-open",
            previewPerson(),
            menuOpen: true,
            height: 408,
            shows: "Merge…"
        ),
        personPageComponent(
            "mac.component.person-page.section-heading-held",
            previewPerson(sections: [
                BoardPerson.Section(
                    kind: .works,
                    count: 8,
                    works: [
                        "Glass Weather", "Weather Song", "Winter Song",
                        "Harbor Song", "Lantern Song", "Orchard Song",
                        "River Song", "Window Song",
                    ]
                    // The preview draws each row's art from its title.
                    .map { BoardPerson.Work($0, $0, false) }
                )
            ]),
            scrolled: 320,
            height: 348,
            shows: "Harbor Song"
        ),
    ]

    /// Juno Vale as the preview's rows draw them.
    private static func previewPerson(
        sections: [BoardPerson.Section] = [],
        hasPicture: Bool = true,
        pictureFromDiscogs: Bool = false,
        membersFromDiscogs: Bool = false
    ) -> BoardPerson {
        BoardPerson(
            name: BoardPerson.juno.name,
            bio: BoardPerson.juno.bio,
            links: ["Wikipedia", "Website", "Discogs"],
            composer: false,
            list: [],
            sections: sections,
            hasPicture: hasPicture,
            pictureFromDiscogs: pictureFromDiscogs,
            membersFromDiscogs: membersFromDiscogs
        )
    }

    /// `person`'s page on the preview's 842 point card. `shows` is a label
    /// the page shows once its reads have answered, `menuOpen` draws the
    /// page's menu open, and `scrolled` scrolls the page that far.
    private static func personPageComponent(
        _ id: String,
        _ person: BoardPerson,
        otherNames: [BridgeOtherName]? = nil,
        menuOpen: Bool = false,
        scrolled: CGFloat? = nil,
        height: CGFloat,
        shows: String
    ) -> ShotScene {
        let size = CGSize(width: 842, height: height)
        let isDrawn: @MainActor (NSView) -> Bool = { host in
            // The page builds its rows as they scroll into view, so it
            // scrolls before the scene looks for them.
            let stands =
                scrolled.map { scrollPage(in: host, to: $0) } ?? true
            return stands
                && elementLabels(in: host, size: size)
                    .contains { $0.contains(shows) }
        }
        return component(
            id,
            width: size.width,
            height: size.height,
            images: coverStore(),
            isDrawn: isDrawn
        ) {
            let uiStore = UiStore()
            let backing = boardLibraryBacking(
                uiStore: uiStore,
                personReads: personPage(person, otherNames: otherNames)
            )
            MacPersonPage(personId: person.name)
                .overlay(alignment: .topTrailing) {
                    if menuOpen {
                        MacMenuInPlace(
                            {
                                MacLibraryPersonMenu(
                                    reader: PersonPageReader(),
                                    reads: PersonEditorReads(),
                                    uiStore: uiStore
                                )
                            }
                        )
                        .padding(.top, ThemeSize.hitTarget - 2)
                    }
                }
                // Padded and clipped as `MacLibraryPage`'s card is, so a
                // scrolled page runs to the card's edges.
                .safeAreaPadding(ThemeSpace.section)
                .frame(
                    height: menuOpen || scrolled != nil ? height : nil,
                    alignment: .top
                )
                .background(Theme.surface)
                .clipShape(RoundedRectangle(cornerRadius: ThemeRadius.panel))
                .libraryEnvironment(backing)
                .environment(uiStore)
                .environment(BugReports.recording())
        }
    }

    /// Scrolls the page under `host` to `offset` from the top of its content,
    /// which a scroll view with an inset shows that far above zero, and
    /// returns whether it stands there.
    static func scrollPage(in host: NSView, to offset: CGFloat) -> Bool {
        guard let scrollView = componentScrollView(in: host) else {
            return false
        }
        let clip = scrollView.contentView
        let origin = offset - scrollView.contentInsets.top
        if abs(clip.bounds.origin.y - origin) >= 0.5 {
            clip.setBoundsOrigin(NSPoint(x: 0, y: origin))
            scrollView.reflectScrolledClipView(clip)
            return false
        }
        return true
    }

    static func componentScrollView(in host: NSView) -> NSScrollView? {
        var views = [host]
        while let view = views.popLast() {
            if let scrollView = view as? NSScrollView { return scrollView }
            views.append(contentsOf: view.subviews)
        }
        return nil
    }
}
