import BaeKit
import Testing

@testable import bae

@Suite("Back from a person's page")
struct PersonPageBackTests {
    @MainActor
    private func session() -> LibraryBrowseSession {
        LibraryBrowseSession(library: .stub(), uiStore: UiStore())
    }

    @MainActor
    @Test("a page opened from the artists list goes back to Artists")
    func artistPageGoesBackToList() {
        let session = session()
        #expect(session.backTitle(in: .artists) == nil)

        session.selectArtist("artist-1")
        #expect(session.backTitle(in: .artists) == "Artists")

        session.goBack(in: .artists)
        #expect(session.selectedArtistId == nil)
        #expect(session.backTitle(in: .artists) == nil)
    }

    @MainActor
    @Test("a composer's page goes back to Composers")
    func composerPageGoesBackToList() {
        let session = session()
        session.selectComposer("composer-1")
        #expect(session.backTitle(in: .composers) == "Composers")

        session.goBack(in: .composers)
        #expect(session.detailSelection == .none)
    }

    @MainActor
    @Test("a section's whole list goes back to the person's page")
    func seeAllGoesBackToPage() {
        let session = session()
        session.selectArtist("artist-1")
        session.openSeeAll(
            PersonSeeAll(
                artistId: "artist-1",
                personName: "Mara Quill",
                section: .albums,
                sectionTitle: "Albums"
            )
        )
        #expect(session.backTitle(in: .artists) == "Mara Quill")

        session.goBack(in: .artists)
        #expect(session.seeAll == nil)
        #expect(session.selectedArtistId == "artist-1")
        #expect(session.backTitle(in: .artists) == "Artists")
    }

    @MainActor
    @Test("opening another person closes the whole list")
    func selectingAnotherPersonClosesSeeAll() {
        let session = session()
        session.selectArtist("artist-1")
        session.openSeeAll(
            PersonSeeAll(
                artistId: "artist-1",
                personName: "Mara Quill",
                section: .works,
                sectionTitle: "Works"
            )
        )
        session.selectArtist("artist-2")
        #expect(session.seeAll == nil)
    }
}
