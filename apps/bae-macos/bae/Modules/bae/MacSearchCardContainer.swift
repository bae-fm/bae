import BaeKit
import BaeKitServices
import BaeKitViews
import MacServices
import SwiftUI

/// The search's results card under the title bar's field, while the card shows
/// and the live search has results. It reads the results and the field's place
/// itself, so new results or a moved field redraw the card and not the window.
struct MacSearchCardContainer: View {
    @CountsBody(MacSearchCardContainer.self)
    private var countsBody

    @Environment(UiStore.self)
    private var uiStore
    @Environment(LibraryProjectionStore.self)
    private var libraryProjections

    /// The search field's text, which opening a result empties.
    @Binding
    var searchText: String
    /// The title bar's measurements, which give where the search field is.
    let measurements: TitleBarMeasurements

    var body: some View {
        // swiftlint:disable:next redundant_discardable_let
        let _ = countsBody
        if uiStore.showSearchPopover,
            let results = libraryProjections.search.value,
            let place = measurements.searchFieldPlace
        {
            // Hangs under the title bar, 4 points below it, with its
            // trailing edge on the field's; the monitor behind it dismisses
            // it on an interaction outside and lets the click through.
            MacSearchCard(
                results: results,
                onSelectAlbum: selectAlbum,
                onSelectTrack: selectTrack,
                onSelectArtist: selectPerson,
                onSelectComposer: selectPerson,
                onSelectWork: selectWork
            )
            // VoiceOver reads the card after the window it hangs over,
            // with results and with none.
            .accessibilityElement(children: .contain)
            .accessibilitySortPriority(-1)
            .background(
                SearchDismissMonitor(
                    searchField: {
                        place.fieldFromCard(
                            width: measurements.searchFieldWidth
                        )
                    },
                    onClickAway: {
                        uiStore.showSearchPopover = false
                        NSApp.keyWindow?.makeFirstResponder(nil)
                    },
                    onScrollAway: {
                        uiStore.showSearchPopover = false
                    }
                )
            )
            .padding(.trailing, place.trailingInset)
            .padding(.top, place.cardTop)
            .frame(
                maxWidth: .infinity,
                maxHeight: .infinity,
                alignment: .topTrailing
            )
        }
    }

    private func selectAlbum(_ albumId: String) {
        close()
        uiStore.navigateToAlbum(albumId)
    }

    private func selectTrack(_ track: BridgeListedTrack) {
        close()
        uiStore.navigateToAlbum(
            track.display.albumId,
            trackId: track.trackId,
            releaseId: track.display.releaseId
        )
    }

    private func selectPerson(_ personId: String) {
        close()
        uiStore.openPerson(personId)
    }

    private func selectWork(_ workId: String) {
        close()
        uiStore.openWork(workId)
    }

    private func close() {
        uiStore.showSearchPopover = false
        searchText = ""
        NSApp.keyWindow?.makeFirstResponder(nil)
    }
}
