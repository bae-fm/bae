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
public struct IosStorageReleases: View {
    @CountsBody(IosStorageReleases.self)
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
                GeometryReader { _ in
                    ScrollView {
                        ReleaseList(filter: filter)
                    }
                    .keepsTopRowOfLists()
                    .iosFillsScrollView()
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

    /// "8 releases · 3.1 GB", from the list's count; empty until it answers.
    /// The list's count read refuses a count without the total size
    /// (`BridgeListQueries`).
    private func summary(_ list: PaginatedList<BridgePhoneReleaseRow>) -> String {
        guard let count = list.count, case .storage(let totalSize, _)? = count.transferExtra else {
            return ""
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

    @Environment(\.libraryHome)
    private var home
    @State
    private var rows = ShortestRow()

    var body: some View {
        LazyVStack(spacing: 0) {
            KeptListRows(list: list) { position in
                row(list.row(at: position))
                    .measuresRow(into: rows)
            }
        }
        .keptList(list)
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
                trailing: release.place.words(in: home),
                art: .cover(release.cover.map(ImageContent.libraryImage)),
                action: nil
            )
        }
        else {
            Color.clear.frame(height: rows.height ?? ThemeSize.hitTarget)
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
    /// Where the release's files are, in words, in a library kept at `home`.
    fileprivate func words(in home: LibraryHome) -> String {
        switch self {
        case .pinned: String(localized: "Pinned")
        case .pinning: String(localized: "Pinning")
        case .inCloud:
            if case .computer(let name) = home {
                KeptLibraryWords.on(name)
            }
            else {
                String(localized: "In cloud")
            }
        case .onAnotherDevice(let device): device.localizedLine
        }
    }
}
