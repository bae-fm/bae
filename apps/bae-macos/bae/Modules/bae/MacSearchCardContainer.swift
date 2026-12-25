import BaeKit
import BaeKitServices
import BaeKitViews
import MacServices
import SwiftUI

/// The search's results card under the title bar's field, while the card shows
/// and the live search has results. It reads the results itself, so a new set
/// redraws the card and not the window.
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
    /// Where the search field is, once the title bar reports it.
    let place: SearchFieldPlace?

    /// The card's height, which with its place sets the region the dismiss
    /// monitor leaves alone, so interactions inside the card don't close it.
    @State
    private var cardHeight: CGFloat = 0

    var body: some View {
        Group {
            if uiStore.showSearchPopover,
                let results = libraryProjections.search.value,
                let place
            {
                // Hangs under the title bar, 4 points below it, with its
                // trailing edge on the field's; the monitor below dismisses it
                // and lets the click through.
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
                .onGeometryChange(for: CGFloat.self) {
                    $0.size.height
                } action: {
                    cardHeight = $0
                }
                .padding(.trailing, place.field.trailingInset)
                .padding(.top, place.cardTop)
                .frame(
                    maxWidth: .infinity,
                    maxHeight: .infinity,
                    alignment: .topTrailing
                )
                .background(
                    SearchDismissMonitor(
                        insideRegions: [
                            TrailingRegion(
                                trailingInset: place.field.trailingInset,
                                top: place.cardTop,
                                width: MacSearchCard.width,
                                height: cardHeight
                            ),
                            place.field,
                        ],
                        onClickAway: {
                            uiStore.showSearchPopover = false
                            NSApp.keyWindow?.makeFirstResponder(nil)
                        },
                        onScrollAway: {
                            uiStore.showSearchPopover = false
                        }
                    )
                )
            }
        }
        .countsLayout(countsBody)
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
