import BaeKit
import ScratchDefaults
import Testing

@testable import LibraryKit
@testable import MacServices

@Suite("Back from a person's page")
struct PersonPageBackTests {
    /// Take the step Back would take in `mode`.
    @MainActor
    private func goBack(
        _ session: LibraryBrowseSession,
        in mode: LibraryBrowserMode
    ) {
        guard let step = session.backStep(in: mode) else {
            Issue.record("Back has no step in \(mode)")
            return
        }
        session.goBack(step)
    }

    @MainActor
    private func session(_ uiStore: UiStore = UiStore())
        -> LibraryBrowseSession
    {
        LibraryBrowseSession(
            library: .stub(),
            uiStore: uiStore,
            defaults: ScratchDefaults()
        )
    }

    @MainActor
    @Test("a page opened from the artists list goes back to Artists")
    func artistPageGoesBackToList() {
        let session = session()
        #expect(session.backTarget(in: .artists) == nil)

        session.selectArtist("artist-1")
        #expect(session.backTarget(in: .artists) == .view(.artists))

        goBack(session, in: .artists)
        #expect(session.selectedArtistId == nil)
        #expect(session.backTarget(in: .artists) == nil)
    }

    @MainActor
    @Test("a composer's page goes back to Composers")
    func composerPageGoesBackToList() {
        let session = session()
        session.selectComposer("composer-1")
        #expect(session.backTarget(in: .composers) == .view(.composers))

        goBack(session, in: .composers)
        #expect(session.selectedComposerId == nil)
    }

    @MainActor
    @Test("a section's whole list goes back to the person's page")
    func seeAllGoesBackToPage() {
        let session = session()
        session.selectArtist("artist-1")
        session.openSeeAll(
            PersonSeeAll(
                personId: "artist-1",
                personName: "Mara Quill",
                section: .albums
            )
        )
        #expect(
            session.backTarget(in: .artists)
                == .seeAll(personName: "Mara Quill")
        )

        goBack(session, in: .artists)
        #expect(session.seeAll == nil)
        #expect(session.selectedArtistId == "artist-1")
        #expect(session.backTarget(in: .artists) == .view(.artists))
    }

    @MainActor
    @Test("the albums view has no Back, even while a whole list is open")
    func albumsViewHasNoBack() {
        let session = session()
        session.selectArtist("artist-1")
        session.openSeeAll(
            PersonSeeAll(
                personId: "artist-1",
                personName: "Mara Quill",
                section: .albums
            )
        )
        #expect(session.backTarget(in: .albums) == nil)

        #expect(session.backStep(in: .albums) == nil)
        #expect(session.seeAll != nil)
    }

    @MainActor
    @Test("opening another person closes the whole list")
    func selectingAnotherPersonClosesSeeAll() {
        let session = session()
        session.selectArtist("artist-1")
        session.openSeeAll(
            PersonSeeAll(
                personId: "artist-1",
                personName: "Mara Quill",
                section: .works
            )
        )
        session.selectArtist("artist-2")
        #expect(session.seeAll == nil)
    }

    @MainActor
    @Test("a page opened over the albums view goes back to the view")
    func pageOverAlbumsGoesBackToAlbums() {
        let uiStore = UiStore()
        let session = session(uiStore)
        uiStore.openPerson("artist-1")
        #expect(session.backTarget(in: .albums) == .view(.albums))

        goBack(session, in: .albums)
        #expect(uiStore.libraryPages.isEmpty)
        #expect(session.backTarget(in: .albums) == nil)
    }

    @MainActor
    @Test("a page opened over the open album goes back to its title")
    func pageOverAnAlbumGoesBackToTheAlbum() {
        let uiStore = UiStore()
        let session = session(uiStore)
        uiStore.selectAlbum("album-1")
        uiStore.openPerson("artist-1")

        #expect(session.backTarget(in: .albums) == .album("album-1"))
    }

    @MainActor
    @Test("a page opened over a page goes back to that page's title")
    func pageOverAPageGoesBackToThePage() {
        let uiStore = UiStore()
        let session = session(uiStore)
        uiStore.openPerson("artist-1")
        uiStore.openWork("work-1")
        #expect(session.backTarget(in: .albums) == .page(.person("artist-1")))

        goBack(session, in: .albums)
        #expect(uiStore.libraryPages == [.person("artist-1")])
        #expect(session.backTarget(in: .albums) == .view(.albums))
    }

    @MainActor
    @Test("a page opened over a picked person goes back to the person")
    func pageOverAPickedPersonGoesBackToThePerson() {
        let uiStore = UiStore()
        let session = session(uiStore)
        uiStore.setLibraryBrowserMode(.artists)
        session.selectArtist("artist-1")
        uiStore.openWork("work-1")

        #expect(session.backTarget(in: .artists) == .page(.person("artist-1")))
        goBack(session, in: .artists)
        #expect(session.selectedArtistId == "artist-1")
        #expect(session.backTarget(in: .artists) == .view(.artists))
    }

    @MainActor
    @Test("a section's whole list over a page goes back to the page")
    func seeAllOverAPageGoesBackToThePage() {
        let uiStore = UiStore()
        let session = session(uiStore)
        uiStore.openPerson("artist-1")
        session.openSeeAll(
            PersonSeeAll(
                personId: "artist-1",
                personName: "Mara Quill",
                section: .works
            )
        )
        #expect(
            session.backTarget(in: .albums) == .seeAll(personName: "Mara Quill")
        )

        goBack(session, in: .albums)
        #expect(session.seeAll == nil)
        #expect(uiStore.libraryPages == [.person("artist-1")])
    }
}
