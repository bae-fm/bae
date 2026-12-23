import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import IosComponents
import IosLibrary
import IosServices
import SwiftUI

/// The Pinning screen, which the Activity sheet's pinning line opens: Retry
/// and Pause or Resume for the queue, how many releases pin at once, then the
/// queue's summary and each release in it, in the order queued, with its
/// state and Cancel. Nothing queued says Nothing to pin.
public struct IosStoragePinning: View {
    @CountsBody(IosStoragePinning.self)
    private var countsBody

    let back: Text

    @Environment(SettingsCalls.self)
    private var calls
    @Environment(ConfigStore.self)
    private var configStore
    @Environment(Downloads.self)
    private var downloads
    @Environment(SessionMessages.self)
    private var messages
    @Environment(BugReports.self)
    private var bugReports

    @State
    private var counts = SettingsRead<BridgeDownloadCounts>("download counts")

    public init(
        back: Text
    ) {
        self.back = back
    }

    public var body: some View {
        IosPinningScreen(
            back: back,
            state: state,
            onRetry: {
                messages.perform("retry downloads") { try await calls.retryDownloads() }
            },
            onPause: {
                let paused = isPaused
                messages.perform("pause or resume downloads") {
                    try await downloads.setDownloadsPaused(!paused)
                }
            }
        ) {
            IosPinsAtOnce(
                selected: configStore.config.maxConcurrentDownloads,
                limit: configStore.config.maxConcurrentTransfers
            ) { count in
                messages.perform("set download concurrency") {
                    try await downloads.setMaxConcurrentDownloads(count)
                }
            }
            GeometryReader { _ in
                ScrollView {
                    switch counts.state {
                    case .loading:
                        EmptyView()
                    case .failed(let error):
                        SettingsReadFailure(error: error) {
                            counts.retry(reportingTo: bugReports)
                        }
                    case .loaded(let counts):
                        IosStoragePinningList(summary: Self.summary(counts))
                    }
                }
                .iosFillsScrollView()
            }
        }
        .task { await counts.follow(calls.downloadCounts) }
        .countsLayout(countsBody)
    }

    /// What the queue allows; while its counts are unknown, nothing acts on
    /// it.
    private var state: IosPinningState {
        guard let counts = counts.value else {
            return IosPinningState(failed: false, paused: false, idle: true)
        }
        return IosPinningState(
            failed: counts.hasFailures,
            paused: counts.wait == .paused,
            idle: !counts.hasEntries
        )
    }

    private var isPaused: Bool { counts.value?.wait == .paused }

    /// The queue's counts, then what holds it back: "1 pinning · 2 queued to
    /// pin · Paused".
    private static func summary(_ counts: BridgeDownloadCounts) -> String {
        FactList.joined(
            bridgePinSummaryParts(total: counts.total).map(\.localizedLine) + [counts.wait?.text]
        )
    }
}

/// The pin queue's rows under its summary, read as a long list: the rows
/// near those on screen, and placeholders for the rest.
private struct IosStoragePinningList: View {
    @CountsBody(IosStoragePinningList.self)
    private var countsBody

    let summary: String

    @Environment(SettingsCalls.self)
    private var calls
    @Environment(SessionMessages.self)
    private var messages

    var body: some View {
        PaginatedListContainer(key: 0) {
            PaginatedList(
                queries: calls.downloadList(),
                onError: { [messages] in messages.show($0) }
            )
        } content: { list in
            LibraryListState(
                list,
                failed: Text("Could not read the pin queue"),
                empty: Text("Nothing to pin")
            ) {
                VStack(spacing: 0) {
                    if !summary.isEmpty {
                        IosListHeading(Text(verbatim: summary), quiet: true)
                    }
                    IosStoragePinningRows(list: list)
                }
            }
        }
        .countsLayout(countsBody)
    }
}

private struct IosStoragePinningRows: View {
    @CountsBody(IosStoragePinningRows.self)
    private var countsBody

    let list: PaginatedList<BridgeDownloadOp>

    @Environment(Downloads.self)
    private var downloads
    @Environment(DownloadStore.self)
    private var downloadStore
    @Environment(SessionMessages.self)
    private var messages
    @State
    private var rows = ShortestRow()

    var body: some View {
        LazyVStack(spacing: 0) {
            ForEach(0..<list.positionCount, id: \.self) { position in
                row(list.row(at: position))
                    .measuresRow(into: rows)
                    .task(id: RowLoadID(epoch: list.loadEpoch, index: position)) {
                        await list.holdPage(containing: position)
                    }
            }
        }
        .fitsWindow(of: list, rows: rows)
        .countsLayout(countsBody)
    }

    @ViewBuilder
    private func row(_ op: BridgeDownloadOp?) -> some View {
        if let op {
            IosPinningRow(
                title: op.release?.title,
                detail: op.detailText,
                state: state(op),
                onCancel: {
                    messages.perform("cancel download") {
                        try await downloads.cancelDownload(op.releaseId)
                    }
                }
            )
        }
        else {
            Color.clear.frame(height: rows.height ?? ThemeSize.hitTarget)
        }
    }

    private func state(_ op: BridgeDownloadOp) -> IosPinningRowState {
        switch op.state {
        case .queued:
            .queued
        case .active:
            .active(downloadStore.downloadProgress(forRelease: op.releaseId))
        case .failed(let error):
            .failed(
                onDetails: {
                    messages.show(
                        DisplayError(line: String(localized: "Could not pin"), detail: error)
                    )
                },
                onRetry: {
                    messages.perform("retry download") {
                        try await downloads.retryDownload(op.releaseId)
                    }
                }
            )
        }
    }
}
