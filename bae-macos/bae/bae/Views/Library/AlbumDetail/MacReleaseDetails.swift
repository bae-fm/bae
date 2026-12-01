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
    let albumTitle: String
    let artist: String
    /// The album's year, which the release shares unless its read says
    /// another.
    let albumYear: Int?
    let onDone: () -> Void

    @State
    private var details: BridgeReleaseDetails?
    @State
    private var error: DisplayError?
    @State
    private var reader: DetailReader<BridgeReleaseDetails>?

    var body: some View {
        VStack(spacing: 0) {
            MacModalHeader(verbatim: albumTitle, subtitle: artist, large: true)
            {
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
            // The facts take 1 part of the width and the credits 1.4.
            HStack(alignment: .top, spacing: ThemeSpace.page) {
                VStack(alignment: .leading, spacing: ThemeSpace.section) {
                    factsSection(details)
                    catalogsSection(details)
                    filesSection(details)
                }
                .frame(maxWidth: .infinity, alignment: .topLeading)
                VStack(alignment: .leading, spacing: ThemeSpace.section) {
                    MacCreditsSection(
                        title: "Musicians",
                        credits: details.musicians,
                        onOpen: open
                    )
                    worksSection(details)
                    MacCreditsSection(
                        title: "Production",
                        credits: details.production,
                        onOpen: open
                    )
                    MacCreditsSection(
                        title: "Other",
                        credits: details.other,
                        onOpen: open
                    )
                }
                .frame(maxWidth: .infinity, alignment: .topLeading)
                .layoutPriority(1.4)
            }
            .padding(ThemeSpace.section)
        }
    }

    @ViewBuilder
    private func factsSection(_ details: BridgeReleaseDetails) -> some View {
        let facts = details.facts(albumYear: albumYear)
        if !facts.isEmpty {
            MacCreditSection(title: "Release") {
                ForEach(Array(facts.enumerated()), id: \.offset) { _, fact in
                    MacFactRow(label: fact.label) {
                        Text(verbatim: fact.value)
                    }
                }
            }
        }
    }

    @ViewBuilder
    private func catalogsSection(_ details: BridgeReleaseDetails)
        -> some View
    {
        if !details.records.isEmpty {
            MacCreditSection(title: "Catalogs") {
                ForEach(details.records, id: \.catalog) { record in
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
        }
    }

    @ViewBuilder
    private func filesSection(_ details: BridgeReleaseDetails) -> some View {
        if !details.otherFiles.isEmpty {
            MacCreditSection(title: "Files") {
                ForEach(details.otherFiles, id: \.id) { file in
                    MacCreditRow(tracks: file.fileSizeText) {
                        MacLinkText(text: file.name) { openDocument(file) }
                    } role: {
                        Text(verbatim: file.kind.text)
                    }
                }
            }
        }
    }

    @ViewBuilder
    private func worksSection(_ details: BridgeReleaseDetails) -> some View {
        if !details.works.isEmpty {
            MacCreditSection(title: "Works") {
                ForEach(details.works, id: \.workId) { work in
                    MacCreditRow(
                        depth: Int(work.depth),
                        tracks: work.tracks.text
                    ) {
                        MacLinkText(text: work.title) { openWork(work.workId) }
                    } role: {
                        MacPeopleText(people: work.composers, onOpen: open)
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
