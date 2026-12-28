import BaeKit
import BaeKitServices
import BaeKitViews
import MacServices
import SwiftUI

/// An album's Details sheet. It follows the release's own live read, whose
/// rows core grouped, and `MacReleaseDetails` draws them.
struct MacReleaseDetailsContainer: View {
    @CountsBody(MacReleaseDetailsContainer.self)
    private var countsBody

    @Environment(AlbumDetailsReads.self)
    private var reads
    @Environment(UiStore.self)
    private var uiStore

    let releaseId: String
    let onDone: () -> Void

    @State
    private var details: BridgeReleaseDetails?
    @State
    private var error: DisplayError?
    @State
    private var reader: DetailReader<BridgeReleaseDetails>?

    var body: some View {
        MacReleaseDetails(
            details: details,
            error: error,
            onDone: onDone,
            onOpen: open,
            onOpenWork: openWork
        )
        .readOnAppear { show() }
        .onDisappear { reader?.close() }
        .countsLayout(countsBody)
    }

    private func open(_ link: BridgePersonLink) {
        uiStore.dismissAllSheets()
        uiStore.navigate(to: link)
    }

    private func openWork(_ page: BridgeWorkPage) {
        uiStore.dismissAllSheets()
        uiStore.openWorkPage(page)
    }

    private func show() {
        let reader =
            reader
            ?? DetailReader(
                open: reads.releaseDetails,
                onValue: { _, read in
                    // A release the library no longer has closes the sheet.
                    guard let read else {
                        onDone()
                        return
                    }
                    details = read
                    error = nil
                },
                onError: { _, failure in error = DisplayError(failure) }
            )
        self.reader = reader
        reader.show(releaseId)
    }
}
