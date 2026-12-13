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
        write.select(detail, save: library.setAlbumHeadDetail) { error in
            uiStore.showError(error, in: .settings)
        }
    }
}

/// The Detail choice's pending write. A replacement waits for the previous
/// call to return before it starts its own write.
@MainActor
@Observable
final class AlbumDetailWrite {
    private enum Write {
        case pending(BridgeAlbumHeadDetail, Task<Void, Never>)
        case cancelled(Task<Void, Never>)

        var selection: BridgeAlbumHeadDetail? {
            if case .pending(let selection, _) = self {
                selection
            }
            else {
                nil
            }
        }

        var task: Task<Void, Never> {
            switch self {
            case .pending(_, let task), .cancelled(let task): task
            }
        }
    }

    private var write: Write?

    var selection: BridgeAlbumHeadDetail? { write?.selection }

    func cancel() {
        if let task = write?.task {
            task.cancel()
            write = .cancelled(task)
        }
    }

    func select(
        _ detail: BridgeAlbumHeadDetail,
        save: @escaping (BridgeAlbumHeadDetail) async throws -> Void,
        report: @escaping (any Error) -> Void
    ) {
        let previous = write?.task
        previous?.cancel()
        #if DEBUG
            let unanswered = UnansweredCount()
            unanswered.change(by: 1)
        #endif
        let task = Task { [weak self] in
            #if DEBUG
                defer { unanswered.change(by: -1) }
            #endif
            await previous?.value
            guard !Task.isCancelled else { return }
            // Once submitted, the write has to finish and deliver its
            // result even if the choice disappears or is replaced.
            let submitted = Task { try await save(detail) }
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
            self?.write = nil
        }
        write = .pending(detail, task)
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
