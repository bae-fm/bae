import BaeKit
import SwiftUI

/// An album's Details sheet: the release's facts, its catalogs and its files
/// at the left, the credits at the right. The sheet follows the release's own
/// live read, whose rows core grouped.
struct MacReleaseDetails: View {
    @Environment(AlbumDetailsReads.self)
    private var reads
    @Environment(UiStore.self)
    private var uiStore
    @Environment(ReleaseEditor.self)
    private var releaseEditor
    @Environment(\.openURL)
    private var openURL

    let releaseId: String
    let onDone: () -> Void

    @State
    private var details: BridgeReleaseDetails?
    @State
    private var error: DisplayError?
    @State
    private var reader: DetailReader<BridgeReleaseDetails>?

    var body: some View {
        VStack(spacing: 0) {
            MacModalHeader(
                verbatim: details?.title ?? "",
                subtitle: details?.artistLine.text,
                large: true
            ) {
                MacButton("Done") { onDone() }
                    .keyboardShortcut(.cancelAction)
            }
            if let error {
                MacNotice(error: error, look: .centered)
            }
            else if let details {
                content(details)
            }
            else {
                Spacer()
            }
        }
        .onAppear { show() }
        .onDisappear { reader?.close() }
    }

    private func content(_ details: BridgeReleaseDetails) -> some View {
        ScrollView {
            // The release's sections take 1 part of the width and the
            // credits 1.4.
            WeightedColumns(weights: [1, 1.4], spacing: ThemeSpace.page) {
                VStack(alignment: .leading, spacing: ThemeSpace.section) {
                    ForEach(
                        Array(details.releaseSections.enumerated()),
                        id: \.offset
                    ) { _, section in
                        releaseSection(section)
                    }
                }
                VStack(alignment: .leading, spacing: ThemeSpace.section) {
                    MacCreditSections(
                        sections: details.creditSections,
                        onOpen: open,
                        onOpenWork: openWork
                    )
                }
            }
            .padding(ThemeSpace.section)
        }
    }

    @ViewBuilder
    private func releaseSection(_ section: BridgeReleaseSection)
        -> some View
    {
        switch section {
        case .release(let facts):
            MacCreditSection(title: "Release") {
                ForEach(Array(facts.enumerated()), id: \.offset) { _, fact in
                    MacCreditRow(secondary: .name) {
                        Text(fact.label)
                    } role: {
                        Text(verbatim: fact.text)
                    }
                }
            }
        case .catalogs(let records):
            MacCreditSection(title: "Catalogs") {
                ForEach(records, id: \.catalog) { record in
                    MacCreditRow {
                        MacLinkText(
                            text: String(
                                localized:
                                    "Open on \(bridgeCatalogName(catalog: record.catalog))"
                            )
                        ) { openURL(record.url) }
                    } role: {
                        EmptyView()
                    }
                }
            }
        case .files(let files):
            MacCreditSection(title: "Files") {
                ForEach(files, id: \.id) { file in
                    MacCreditRow(tracks: file.fileSizeText) {
                        MacLinkText(text: file.name) { openDocument(file) }
                    } role: {
                        Text(verbatim: file.kind.text)
                    }
                }
            }
        }
    }

    private func open(_ link: BridgePersonLink) {
        uiStore.dismissAllModals()
        uiStore.navigate(to: link)
    }

    private func openWork(_ workId: String) {
        uiStore.dismissAllModals()
        uiStore.navigateToWork(workId)
    }

    /// Open the file in the document viewer.
    private func openDocument(_ file: BridgeFile) {
        let read = releaseEditor.readReleaseDocument
        let releaseId = releaseId
        uiStore.openDocument(name: file.name) {
            try await read(releaseId, file.id)
        }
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
