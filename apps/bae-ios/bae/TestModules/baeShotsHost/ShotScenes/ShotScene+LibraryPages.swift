@testable import BaeKitServices
@testable import BaeKitStore
import BaeKitViews
import SwiftUI

@testable import BaeKit
@testable import IosLibrary
@testable import ShotsHarness

extension ShotScene {
    /// The pages the library screen opens (`ios.library.person`,
    /// `.composer`, `.work`, `.libraries`), each as the
    /// board draws it: over the library, with the boards' track in the bar,
    /// and named by the screen its back button returns to.
    static let libraryPageScenes: [ShotScene] = [
        ShotScene(id: "ios.library.person") { personPage(BoardPerson.juno) },
        // The bar's menu button comes before the bio's More in reading order.
        ShotScene(id: "ios.library.person.menu", touches: "More#1") {
            personPage(BoardPerson.juno)
        },
        ShotScene(id: "ios.library.person.band") { personPage(BoardPerson.band) },
        ShotScene(id: "ios.library.person.long") { personPage(BoardPerson.mara) },
        ShotScene(id: "ios.library.person.composer") {
            personPage(BoardPerson.ada, back: "Composers")
        },
        // The header half gone, a full strength gone, and a section's
        // heading pinned under the bar.
        ShotScene(id: "ios.library.person.scrolled-half") {
            personPage(BoardPerson.juno, scrolled: 118)
        },
        ShotScene(id: "ios.library.person.scrolled") {
            personPage(BoardPerson.juno, scrolled: 236)
        },
        ShotScene(id: "ios.library.person.scrolled-long-name") {
            personPage(BoardPerson.band, scrolled: 300)
        },
        ShotScene(id: "ios.library.person.scrolled-pinned") {
            personPage(BoardPerson.juno, scrolled: 320)
        },
        ShotScene(id: "ios.library.person.not-in-library") { personPage(BoardPerson.odile) },
        ShotScene(id: "ios.library.person.lists-fetching") {
            personPage(BoardPerson.odileFetching)
        },
        ShotScene(id: "ios.library.person.lists-unreachable") {
            personPage(BoardPerson.odileUnreachable)
        },
        ShotScene(id: "ios.library.person.no-record") { personPage(BoardPerson.tomas) },
        ShotScene(id: "ios.library.person.discogs-notice") {
            personPage(BoardPerson.odileDiscogs)
        },
        ShotScene(id: "ios.library.person.link-ask") {
            personPage(BoardPerson.juno, asking: true)
        },
        ShotScene(id: "ios.library.person.failed") {
            let shot = ShotLibrary(elapsed: 72, track: .glassWeather)
            let head: DetailQuery<BridgePersonHead> = shot.failing(
                BridgeError.Diagnostic(
                    category: .databaseBusy,
                    detail: "database is locked"
                )
            )
            shot.library = Library(
                personReads: PersonReads(openPage: { _ in () }, head: { head })
            )
            shot.playing()
            return shot.stage(
                IosLibraryPerson(personId: "board-juno-vale", back: Text("Artists"))
            )
        },
        ShotScene(id: "ios.library.work") {
            workPage()
        },
        ShotScene(
            id: "ios.library.work.track-menu",
            touches: [
                .hold("Low Tide Suite: I. Ebb, Northlight String Quartet, Blue Room Sessions, 7:12")
            ]
        ) {
            workPage()
        },
        // The row half gone, wholly gone, and wholly gone under a title too
        // long for the bar.
        ShotScene(id: "ios.library.work.scrolled-half") {
            workPage(scrolled: 35)
        },
        ShotScene(id: "ios.library.work.scrolled") {
            workPage(scrolled: 70)
        },
        ShotScene(id: "ios.library.work.scrolled-long-name") {
            workPage(BoardComposers.longNamedSuite, scrolled: 70)
        },
        ShotScene(id: "ios.library.libraries") {
            let shot = ShotLibrary()
            shot.listing(BoardLibrary.libraries)
            // The screen's read task ends once the screen has the list.
            let pending = WindowPendingWork()
            return shot.stage(
                IosLibraryLibraries(back: Text("Albums"))
                    .environment(\.windowPendingWork, pending),
                isDrawn: { _ in pending.isIdle }
            )
        },
    ]

    /// The Low Tide Suite's page over the library, with the boards' track in
    /// the bar.
    private static func workPage(
        _ page: WorkPageValue = BoardComposers.lowTideSuite,
        scrolled: CGFloat = 0
    ) -> ShotStage {
        let shot = ShotLibrary()
        let head = shot.awaited(
            KeyedDetailQuery.fixed(answers: shot.answers) {
                (id: String) in
                id == page.work.workId ? page.work : nil
            }
        )
        let parts = shot.awaited(
            KeyedDetailQuery.fixed(answers: shot.answers) {
                (id: String) in
                id == page.work.workId ? page.parts : nil
            }
        )
        let releases = shot.awaited(
            KeyedDetailQuery.fixed(answers: shot.answers) {
                (id: String) in
                id == page.work.workId ? page.releases : nil
            }
        )
        let tracks = shot.awaited(
            KeyedDetailQuery.fixed(answers: shot.answers) {
                (id: String) in
                id == page.work.workId ? page.tracks : nil
            }
        )
        let sections = shot.awaited(
            KeyedDetailQuery.fixed(answers: shot.answers) {
                (id: String) in
                id == page.work.workId ? page.sections : nil
            }
        )
        let canCreate = shot.awaited(PulledValues.fixed(true))
        shot.library = Library(
            workPageReads: WorkPageReads(
                head: { head },
                parts: { parts },
                releases: { releases },
                tracks: { tracks },
                sections: { sections }
            ),
            playlistReads: PlaylistReads(canCreatePlaylist: { canCreate })
        )
        shot.playing()
        return shot.stage(
            IosLibraryWork(workId: page.work.workId, back: Text("Back")),
            isDrawn: { scrolled == 0 || $0.hasScrolled(to: scrolled) }
        )
    }

    /// `page`'s person page, opened from `back`, scrolled `scrolled` points
    /// and with the Open link? question over it when `asking`, or with the
    /// sheet `sheet` over it, drawn once `isSheetDrawn` holds. `prepare` sets
    /// what the scene's sheet reads in the library, before the page opens.
    static func personPage(
        _ page: BoardPerson.Page,
        back: String = "Artists",
        scrolled: CGFloat = 0,
        asking: Bool = false,
        sheet: AnyView? = nil,
        prepare: (ShotLibrary) -> Void = { _ in },
        isSheetDrawn: @escaping @MainActor (UIView) -> Bool = { _ in true }
    ) -> ShotStage {
        let shot = ShotLibrary(elapsed: 72, track: .glassWeather)
        prepare(shot)
        let head = shot.awaited(
            KeyedDetailQuery.fixed(answers: shot.answers) {
                (id: String) in id == page.head.personId ? page.head : nil
            }
        )
        let listing = shot.awaited(PulledValues.fixed(page.listing))
        let shownText = shot.awaited(PulledValues.fixed(page.shownText))
        let works = personWorks(page, in: shot)
        let sectionAlbums = page.albums.mapValues { listedAlbums($0, in: shot) }
        let sectionPeople = page.people.mapValues {
            membershipSection($0, discogs: page.membersDiscogs, in: shot)
        }
        shot.library = Library(
            personReads: PersonReads(
                openPage: { _ in () },
                head: { head },
                listing: { _, _ in listing },
                listedAlbums: { _, section in
                    sectionAlbums[section] ?? .fixed([], answers: UnansweredCount())
                },
                listedWorks: { _ in works },
                shownText: { _, _ in shownText },
                members: { _, section in
                    sectionPeople[section] ?? .fixed([], answers: UnansweredCount())
                }
            )
        )
        shot.playing()
        let container = IosLibraryPerson(
            personId: page.head.personId,
            back: Text(verbatim: back)
        )
        if let sheet {
            return shot.stage(
                container.sheet(isPresented: .constant(true)) { sheet },
                isDrawn: { $0.windowPresentsSheets(1) && isSheetDrawn($0) }
            )
        }
        let screen =
            container
            .overlay {
                if asking {
                    OpenLinkAlert(
                        url: "https://junovale.example/",
                        isPresented: .constant(true),
                        onOpen: {}
                    )
                }
            }
        return shot.stage(screen, isDrawn: { scrolled == 0 || $0.hasScrolled(to: scrolled) })
    }

    /// The list of the albums of one section of a person's page, which has
    /// all of `rows`.
    private static func listedAlbums(
        _ rows: [BridgeListedAlbum],
        in shot: ShotLibrary
    ) -> BridgeListQueries<BridgeListedAlbum> {
        shot.awaited(
            BridgeListQueries.fixed(
                rows,
                answers: shot.answers,
                sectionEnd: .listedAlbums(rows.count, discogs: nil)
            )
        )
    }

    /// The list of the members or bands of one section of a person's page,
    /// which has all of `rows`, with where its Discogs notice leads.
    private static func membershipSection(
        _ rows: [BridgePersonMember],
        discogs: BridgeMembershipDiscogsPages,
        in shot: ShotLibrary
    ) -> BridgeListQueries<BridgePersonMember> {
        shot.awaited(
            BridgeListQueries.fixed(
                rows,
                answers: shot.answers,
                sectionEnd: .members(rows.count, discogs: discogs)
            )
        )
    }

    /// The list of `page`'s works, of which the page shows as many as its works
    /// section says. A page with no works section never opens the list, so the
    /// scene waits for the list's answer only when the page has one.
    private static func personWorks(
        _ page: BoardPerson.Page,
        in shot: ShotLibrary
    ) -> BridgeListQueries<BridgeListedWork> {
        if page.works.isEmpty { return .fixed([], answers: UnansweredCount()) }
        let worksShown = page.listing.sections.first { $0.kind == .works }
            .map { Int($0.shown) }
        return shot.awaited(
            BridgeListQueries.fixed(
                page.works,
                answers: shot.answers,
                sectionEnd: worksShown.map(PersonSectionEnd.shown)
            )
        )
    }
}

extension UIView {
    /// Scroll the first scroll view under this one to `offset` points, and
    /// whether it has got there: a page that is drawn scrolled starts at the
    /// top and the shot waits for it to move.
    @MainActor
    func hasScrolled(to offset: CGFloat) -> Bool {
        guard let scrollView = firstScrollView() else { return false }
        if abs(scrollView.contentOffset.y + scrollView.adjustedContentInset.top - offset) < 1 {
            return true
        }
        scrollView.setContentOffset(
            CGPoint(x: 0, y: offset - scrollView.adjustedContentInset.top),
            animated: false
        )
        return false
    }

    @MainActor
    private func firstScrollView() -> UIScrollView? {
        if let scrollView = self as? UIScrollView, scrollView.contentSize.height > 0 {
            return scrollView
        }
        return subviews.lazy.compactMap { $0.firstScrollView() }.first
    }
}
