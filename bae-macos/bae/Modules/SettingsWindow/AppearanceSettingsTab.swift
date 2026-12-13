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
    @State
    private var pending: BridgeAlbumHeadDetail?
    @State
    private var write: Task<Void, Never>?

    var body: some View {
        MacPictureChoice(
            label: String(localized: "Detail"),
            values: [BridgeAlbumHeadDetail.less, .more],
            selected: pending ?? configStore.config.albumHeadDetail,
            title: { $0.title },
            onSelect: setDetail,
            picture: { MacAlbumSketch(level: $0) }
        )
        .onDisappear {
            write?.cancel()
            pending = nil
        }
        .countsLayout(countsBody)
    }

    private func setDetail(_ detail: BridgeAlbumHeadDetail) {
        let previous = write
        previous?.cancel()
        pending = detail
        write = Task {
            await previous?.value
            guard !Task.isCancelled else { return }
            do {
                try await library.setAlbumHeadDetail(detail)
            }
            catch is CancellationError {
                // The view stops drawing the pending value below.
            }
            catch {
                if !Task.isCancelled { uiStore.showError(error, in: .settings) }
            }
            guard !Task.isCancelled else { return }
            pending = nil
            write = nil
        }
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
