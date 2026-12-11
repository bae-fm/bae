import BaeKit
import BaeKitServices
import BaeKitViews
import MacComponents
import MacServices
import SwiftUI

struct AppearanceSettingsTab: View {
    @CountsBody(AppearanceSettingsTab.self)
    private var countsBody

    @Environment(ConfigStore.self)
    private var configStore
    @Environment(Library.self)
    private var library
    @Environment(UiStore.self)
    private var uiStore

    var body: some View {
        SettingsPane(.appearance) {
            Form {
                MacSection {
                    AppearanceControls()
                    MacRow {
                        MacPictureChoice(
                            label: String(localized: "Detail"),
                            values: [BridgeAlbumHeadDetail.less, .more],
                            selected: configStore.config.albumHeadDetail,
                            title: { $0.title },
                            onSelect: setDetail,
                            picture: { MacAlbumSketch(level: $0) }
                        )
                    } label: {
                        Text("Detail")
                    }
                }
            }
            .formStyle(.settings)
        }
        .countsLayout(countsBody)
    }

    private func setDetail(_ detail: BridgeAlbumHeadDetail) {
        Task {
            do {
                try await library.setAlbumHeadDetail(detail)
            }
            catch {
                uiStore.showError(error)
            }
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
