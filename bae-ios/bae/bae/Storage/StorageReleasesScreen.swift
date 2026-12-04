import BaeKit
import SwiftUI

/// The Releases page under Storage: the library's releases by album title,
/// each with its cover, its credits, its files' size and where its files are on this
/// iPhone, which the person only reads. A segmented control keeps all of
/// them, the ones this iPhone keeps whole, or the rest, and a line under it
/// counts the shown list.
struct StorageReleasesScreen: View {
    let back: Text

    @Environment(SettingsCalls.self)
    private var calls

    @State
    private var filter = ReleaseFilter.all
    @State
    private var releases = SettingsRead<[BridgePhoneReleaseRow]>("phone releases")
    @State
    private var counts = SettingsRead<BridgePhoneReleaseCounts>("phone release counts")

    var body: some View {
        IosScreen(Text("Releases"), back: back) {
            VStack(spacing: 0) {
                IosSegmentedControl(
                    Text("Show"),
                    options: ReleaseFilter.allCases,
                    selection: $filter,
                    wide: true,
                    words: \.words
                )
                .padding(.horizontal, ThemeSpace.edge)
                .padding(.vertical, ThemeSpace.related)
                GeometryReader { screen in
                    ScrollView {
                        list
                    }
                    .environment(\.iosScreenRemainingHeight, screen.size.height)
                }
            }
        }
        .task(id: filter) { [filter] in
            await releases.follow { calls.phoneReleases(filter.bridge) }
        }
        .task(id: filter) { [filter] in
            await counts.follow { calls.phoneReleaseCounts(filter.bridge) }
        }
    }

    @ViewBuilder
    private var list: some View {
        switch (releases.state, counts.state) {
        case (.failed(let error), _), (_, .failed(let error)):
            SettingsReadFailure(error: error, retry: retry)
        case (.loaded(let rows), .loaded(let counts)):
            LazyVStack(alignment: .leading, spacing: 0) {
                IosListHeading(Text(verbatim: summary(counts)), quiet: true)
                if rows.isEmpty {
                    IosContentUnavailable(Text("No releases"))
                        .iosFillsScreen()
                }
                ForEach(rows, id: \.releaseId) { release in
                    IosLibraryRow(
                        title: release.title,
                        subtitle: FactList.joined([
                            release.artistLine.text, release.totalSize.fileSizeText,
                        ]),
                        trailing: release.place.words,
                        art: .cover(release.cover.map(ImageContent.libraryImage)),
                        action: nil
                    )
                }
            }
        case (.loading, _), (_, .loading):
            EmptyView()
        }
    }

    /// "8 releases · 3.1 GB".
    private func summary(_ counts: BridgePhoneReleaseCounts) -> String {
        FactList.joined([
            String(localized: "\(Int(counts.releases)) releases"),
            counts.totalSize.fileSizeText,
        ])
    }

    private func retry() {
        releases.retry()
        counts.retry()
    }
}

/// Which releases the page lists.
private enum ReleaseFilter: CaseIterable, Hashable {
    case all
    case pinned
    case notPinned

    var bridge: BridgePhoneReleaseFilter {
        switch self {
        case .all: .all
        case .pinned: .pinned
        case .notPinned: .notPinned
        }
    }

    var words: Text {
        switch self {
        case .all: Text("All")
        case .pinned: Text("Pinned")
        case .notPinned: Text("Not pinned")
        }
    }
}

extension BridgePhoneReleasePlace {
    /// Where the release's files are, in words.
    fileprivate var words: String {
        switch self {
        case .pinned: String(localized: "Pinned")
        case .pinning: String(localized: "Pinning")
        case .inCloud: String(localized: "In cloud")
        case .onAnotherDevice: String(localized: "On another device")
        }
    }
}
