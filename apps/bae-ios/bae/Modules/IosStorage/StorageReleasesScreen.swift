import BaeKit
import BaeKitServices
import BaeKitViews
import IosComponents
import IosLibrary
import IosServices
import SwiftUI

/// The Releases page under Storage: the library's releases by album title,
/// each with its cover, its credits, its files' size and where its files are
/// on this iPhone, which the person only reads. A segmented control keeps all of
/// them, the ones this iPhone keeps whole, or the rest, and a line under it
/// counts the shown list.
public struct StorageReleasesScreen: View {
    @CountsBody(StorageReleasesScreen.self)
    private var countsBody

    let back: Text

    @State
    private var filter = BridgePhoneReleaseFilter.all

    public init(
        back: Text
    ) {
        self.back = back
    }

    public var body: some View {
        IosScreen(Text("Releases"), back: back) {
            VStack(spacing: 0) {
                IosSegmentedControl(
                    Text("Show"),
                    options: [.all, .pinned, .notPinned],
                    selection: filter,
                    onSelect: { filter = $0 },
                    wide: true,
                    words: \.words
                )
                .padding(.horizontal, ThemeSpace.edge)
                .padding(.vertical, ThemeSpace.related)
                GeometryReader { screen in
                    ScrollView {
                        ReleaseList(filter: filter)
                    }
                    .environment(\.iosScreenRemainingHeight, screen.size.height)
                }
            }
        }
        .countsLayout(countsBody)
    }
}

/// The releases under `filter`, read as a long list: the rows near those on
/// screen, and placeholders for the rest. Choosing another filter opens its
/// list, and the rows of the last one stay until the new ones answer.
private struct ReleaseList: View {
    @CountsBody(ReleaseList.self)
    private var countsBody

    let filter: BridgePhoneReleaseFilter

    @Environment(SettingsCalls.self)
    private var calls
    @Environment(SessionMessages.self)
    private var messages

    var body: some View {
        PaginatedListContainer(key: filter) {
            PaginatedList(
                queries: calls.phoneReleaseList(filter),
                onError: { [messages] in messages.show($0) }
            )
        } content: { list in
            if list.initialLoadError == nil, list.count?.rows == 0 {
                VStack(spacing: 0) {
                    IosListHeading(Text(verbatim: summary(list)), quiet: true)
                    IosContentUnavailable(Text("No releases"))
                        .padding(.top, ThemeSpace.edge)
                }
            }
            else {
                LibraryListState(
                    list,
                    failed: Text("Could not read the releases"),
                    empty: Text("No releases")
                ) {
                    VStack(spacing: 0) {
                        IosListHeading(Text(verbatim: summary(list)), quiet: true)
                        ReleaseRows(list: list)
                    }
                }
            }
        }
        .countsLayout(countsBody)
    }

    /// "8 releases · 3.1 GB", from the list's count, which always carries the
    /// total size.
    private func summary(_ list: PaginatedList<BridgePhoneReleaseRow>) -> String {
        guard let count = list.count else { return "" }
        guard case .storage(let totalSize, _)? = count.transferExtra else {
            preconditionFailure("the release list count carried \(count)")
        }
        return FactList.joined([
            String(localized: "\(Int(count.rows)) releases"), totalSize.fileSizeText,
        ])
    }
}

private struct ReleaseRows: View {
    @CountsBody(ReleaseRows.self)
    private var countsBody

    let list: PaginatedList<BridgePhoneReleaseRow>

    @State
    private var rows = MeasuredRows()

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
    private func row(_ release: BridgePhoneReleaseRow?) -> some View {
        if let release {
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
        else {
            Color.clear.frame(height: rows.shortest ?? ThemeSize.hitTarget)
        }
    }
}

extension BridgePhoneReleaseFilter {
    /// The segment's words.
    fileprivate var words: Text {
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
