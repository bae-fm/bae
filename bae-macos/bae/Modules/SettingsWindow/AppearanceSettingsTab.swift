import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import MacComponents
import MacServices
import Observation
import SwiftUI

struct AppearanceSettingsTab: View {
    @CountsBody(AppearanceSettingsTab.self)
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
        .onDisappear { write.cancel() }
        .countsLayout(countsBody)
    }

    private func setDetail(_ detail: BridgeAlbumHeadDetail) {
        write.select(detail, library: library) { error in
            uiStore.showError(error)
        }
    }
}

/// The Detail choice's pending write. A replacement waits for the previous
/// call to return before it starts its own write.
@MainActor
@Observable
final class AlbumDetailWrite {
    private struct Pending {
        let detail: BridgeAlbumHeadDetail
        let task: Task<Void, Never>
    }

    private var pending: Pending?

    var selection: BridgeAlbumHeadDetail? { pending?.detail }

    func cancel() {
        pending?.task.cancel()
        pending = nil
    }

    func select(
        _ detail: BridgeAlbumHeadDetail,
        library: Library,
        report: @escaping (any Error) -> Void
    ) {
        pending?.task.cancel()
        #if DEBUG
            let unanswered = UnansweredCount()
            unanswered.change(by: 1)
        #endif
        let task = library.albumHeadDetailWrites.enqueue { [weak self] in
            #if DEBUG
                defer { unanswered.change(by: -1) }
            #endif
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
                // The view stops drawing the pending value below.
            }
            catch {
                report(error)
            }
            guard !Task.isCancelled else { return }
            self?.pending = nil
        }
        pending = Pending(detail: detail, task: task)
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
