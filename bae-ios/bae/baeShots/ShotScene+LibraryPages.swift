import SwiftUI

@testable import BaeKit
@testable import baeViews

extension ShotScene {
    /// The pages the library screen opens (`ios.library.person`,
    /// `.composer`, `.work`, `.libraries`), each as the
    /// board draws it: over the library, with the boards' track in the bar,
    /// and named by the screen its back button returns to.
    static let libraryPageScenes: [ShotScene] = [
        ShotScene(id: "ios.library.person") { personPage(BoardPerson.juno) },
        ShotScene(id: "ios.library.person.menu", taps: "More") {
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
            personPage(BoardPerson.juno, scrolled: 600)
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
            shot.library = Library(personReads: PersonReads(head: { head }))
            shot.playing()
            return shot.stage(
                PersonPageContainer(personId: "board-juno-vale", back: Text("Artists"))
            )
        },
        ShotScene(id: "ios.library.work") {
            workPage()
        },
        ShotScene(
            id: "ios.library.work.track-menu",
            taps: "Options for Low Tide Suite: I. Ebb"
        ) {
            workPage()
        },
        ShotScene(id: "ios.library.libraries") {
            let shot = ShotLibrary()
            shot.listing(BoardLibrary.libraries)
            return shot.stage(LibrariesScreenContainer(back: Text("Albums")))
        },
    ]

    /// The Low Tide Suite's page over the library, with the boards' track in
    /// the bar.
    private static func workPage() -> ShotStage {
        let shot = ShotLibrary()
        let work = shot.awaited(
            KeyedDetailQuery.fixed(answers: shot.answers) {
                (id: String) in
                id == BoardComposers.lowTideSuite.work.workId
                    ? BoardComposers.lowTideSuite : nil
            }
        )
        let playlists = shot.awaited(PulledValues.fixed(BoardPlaylists.listing))
        shot.library = Library(workDetail: { work }, playlists: { playlists })
        shot.playing()
        return shot.stage(
            WorkPageContainer(
                workId: BoardComposers.lowTideSuite.work.workId,
                back: Text("Back")
            )
        )
    }

    /// `page`'s person page, opened from `back`, scrolled `scrolled` points
    /// and with the Open link? question over it when `asking`.
    private static func personPage(
        _ page: BoardPerson.Page,
        back: String = "Artists",
        scrolled: CGFloat = 0,
        asking: Bool = false
    ) -> ShotStage {
        let shot = ShotLibrary(elapsed: 72, track: .glassWeather)
        let head = shot.awaited(
            KeyedDetailQuery.fixed(answers: shot.answers) {
                (id: String) in id == page.head.artistId ? page.head : nil
            }
        )
        let sections = shot.awaited(PulledValues.fixed(page.sections))
        let shownText = shot.awaited(PulledValues.fixed(page.shownText))
        // A page with no works section never opens the works list, so the scene
        // waits for the list's answer only when the page has one.
        let works =
            page.works.isEmpty
            ? BridgeListQueries<BridgeComposerDetailRow>.fixed([], answers: UnansweredCount())
            : shot.awaited(BridgeListQueries.fixed(page.works, answers: shot.answers))
        var albums: [BridgePersonSectionKind: BridgeListQueries<BridgeAlbumAppearance>] = [:]
        for (kind, rows) in page.albums {
            albums[kind] = shot.awaited(BridgeListQueries.fixed(rows, answers: shot.answers))
        }
        let sectionAlbums = albums
        var people: [BridgePersonSectionKind: BridgeListQueries<BridgePersonMember>] = [:]
        for (kind, rows) in page.people {
            people[kind] = shot.awaited(BridgeListQueries.fixed(rows, answers: shot.answers))
        }
        let sectionPeople = people
        shot.library = Library(
            personReads: PersonReads(
                head: { head },
                sections: { _, _ in sections },
                shownText: { _, _ in shownText },
                albums: { _, kind in
                    sectionAlbums[kind] ?? .fixed([], answers: UnansweredCount())
                },
                members: { _, kind in
                    sectionPeople[kind] ?? .fixed([], answers: UnansweredCount())
                },
                works: { _ in works }
            )
        )
        shot.playing()
        let screen = PersonPageContainer(personId: page.head.artistId, back: Text(verbatim: back))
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
}

extension UIView {
    /// Scroll the first scroll view under this one to `offset` points, and
    /// whether it has got there: a page that is drawn scrolled starts at the
    /// top and the shot waits for it to move.
    @MainActor
    fileprivate func hasScrolled(to offset: CGFloat) -> Bool {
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
