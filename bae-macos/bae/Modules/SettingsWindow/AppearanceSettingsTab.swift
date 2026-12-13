import BaeKit
import BaeKitServices
import BaeKitViews
import MacComponents
import MacServices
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

    @State
    private var write: Write?

    var body: some View {
        MacPictureChoice(
            label: String(localized: "Detail"),
            values: [BridgeAlbumHeadDetail.less, .more],
            selected: write?.selection ?? configStore.config.albumHeadDetail,
            title: { $0.title },
            onSelect: setDetail,
            picture: { MacAlbumSketch(level: $0) }
        )
        .onDisappear {
            if let task = write?.task {
                task.cancel()
                write = .cancelled(task)
            }
        }
        .countsLayout(countsBody)
    }

    private func setDetail(_ detail: BridgeAlbumHeadDetail) {
        let previous = write?.task
        previous?.cancel()
        let task = Task {
            await previous?.value
            guard !Task.isCancelled else { return }
            do {
                try await library.setAlbumHeadDetail(detail)
            }
            catch is CancellationError {
                // The view stops drawing the pending value below.
            }
            catch {
                uiStore.showError(error, in: .settings)
            }
            guard !Task.isCancelled else { return }
            write = nil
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
