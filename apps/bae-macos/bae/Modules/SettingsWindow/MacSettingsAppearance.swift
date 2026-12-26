import BaeKit
import BaeKitConcurrency
import BaeKitServices
import BaeKitStore
import BaeKitViews
import MacComponents
import MacServices
import OSLog
import Observation
import SwiftUI

private let logger = Logger.bae("MacSettingsAppearance")

struct MacSettingsAppearance: View {
    @CountsBody(MacSettingsAppearance.self)
    private var countsBody

    var body: some View {
        SettingsPane(.appearance) {
            Form {
                MacSection {
                    AppearanceControls()
                    MacRow {
                        AlbumDetailChoice()
                    } label: {
                        Text("Detail")
                    }
                }
            }
            .formStyle(.settings)
        }
        .countsLayout(countsBody)
    }
}

private struct AlbumDetailChoice: View {
    @CountsBody(AlbumDetailChoice.self)
    private var countsBody

    @Environment(BugReports.self)
    private var bugReports
    @Environment(ConfigStore.self)
    private var configStore
    @Environment(Library.self)
    private var library
    @Environment(UiStore.self)
    private var uiStore

    @State
    private var write = AlbumDetailWrite()

    var body: some View {
        MacPictureChoice(
            label: String(localized: "Detail"),
            values: [BridgeAlbumHeadDetail.less, .more],
            selected: write.selection ?? configStore.config.albumHeadDetail,
            title: { $0.title },
            onSelect: setDetail,
            picture: { MacAlbumSketch(level: $0) }
        )
        .countsLayout(countsBody)
    }

    private func setDetail(_ detail: BridgeAlbumHeadDetail) {
        write.select(detail, library: library, bugReporter: bugReports) {
            error in
            uiStore.showError(error)
        }
    }
}

/// The Detail choice's pending write. A replacement waits for the previous
/// call to return before it starts its own write, and counts from the choice.
/// Leaving Appearance takes no choice back, so only a newer choice cancels a
/// write that has not started.
@MainActor
@Observable
final class AlbumDetailWrite {
    private var pending: BridgeAlbumHeadDetail?
    /// Runs the write of `pending`.
    @ObservationIgnored
    private let write = CancellableTaskSlot()

    var selection: BridgeAlbumHeadDetail? { pending }

    func select(
        _ detail: BridgeAlbumHeadDetail,
        library: Library,
        bugReporter: BugReports,
        report: @escaping (any Error) -> Void
    ) {
        write.replace(task: {
            library.albumHeadDetailWrites.enqueue(
                counting: library.unanswered
            ) { [weak self] in
                guard !Task.isCancelled else { return }
                // Once submitted, the write has to finish and deliver its
                // result even if the choice disappears or is replaced.
                let submitted = Task {
                    try await library.setAlbumHeadDetail(detail)
                }
                do {
                    try await submitted.value
                }
                catch is CancellationError {
                    // Nothing cancels `submitted`, so a cancellation is a bug.
                    report(
                        logger.reportBug(
                            operation: "Save the Detail choice",
                            detail: AppBug(
                                "a write of the Detail choice ended as cancelled",
                                localDetail:
                                    "the write of \(String(describing: detail))"
                            ),
                            to: bugReporter
                        )
                    )
                }
                catch {
                    report(error)
                }
                guard !Task.isCancelled else { return }
                self?.pending = nil
            }
        })
        pending = detail
    }
}

extension BridgeAlbumHeadDetail {
    /// The words Appearance names this choice by.
    public var title: String {
        switch self {
        case .less: String(localized: "album-head-detail.less")
        case .more: String(localized: "album-head-detail.more")
        }
    }
}
