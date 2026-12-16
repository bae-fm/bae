import BaeKit
import BaeKitServices
import BaeKitViews
import IosComponents
import SwiftUI
import os.log

private let logger = Logger.bae("LibraryDetailsSheet")

/// A library in a sheet titled with its name, with Done: how it stands with
/// its storage, when it last synced, and where it is stored. The bridge
/// answers from the open library's live sync status, or for one that isn't
/// open reads it as this iPhone last knew it, without opening it. A library
/// with no storage says it isn't synced.
public struct LibraryDetailsSheet: View {
    @CountsBody(LibraryDetailsSheet.self)
    private var countsBody

    let library: BridgeLibrary
    let readStanding: @Sendable (_ libraryId: String) async throws -> BridgeLibraryStanding

    @State
    private var standing = LibraryStandingRead()

    public init(
        library: BridgeLibrary,
        readStanding:
            @escaping @Sendable (_ libraryId: String) async throws -> BridgeLibraryStanding
    ) {
        self.library = library
        self.readStanding = readStanding
    }

    /// The sheet's height, as the board draws it.
    private static var height: CGFloat { 520 }

    public var body: some View {
        IosSheet(
            Text(verbatim: library.title),
            end: .done,
            height: IosSheetHeight(points: Self.height, orLarge: true)
        ) {
            ScrollView {
                IosSection {
                    if case .openable(let storage?) = library.state {
                        IosList {
                            storageRows(storage)
                                .modifier(LibraryStandingRows(standing: standing))
                        }
                        .task(id: library.id) {
                            await standing.load(library.id, using: readStanding)
                        }
                    }
                    else {
                        IosList {
                            IosRow(Text("Status"), value: Text("Not synced"))
                        }
                    }
                }
            }
        }
        .countsLayout(countsBody)
    }

    @ViewBuilder
    private func storageRows(_ storage: BridgeStorageLocation) -> some View {
        IosRow(Text("Provider"), value: Text(verbatim: storage.displayName))
        switch storage {
        case .s3(let bucket, let region, let endpoint, _):
            if let endpoint {
                IosRow(Text("Endpoint"), value: Text(verbatim: endpoint))
            }
            IosRow(Text("Region"), value: Text(verbatim: region))
            IosRow(Text("Bucket"), value: Text(verbatim: bucket))
        case .dropbox, .oneDrive:
            if let account = storage.accountLabel {
                IosRow(Text("Account"), value: Text(verbatim: account))
            }
            if let folder = storage.folderLabel {
                IosRow(Text("Folder"), value: Text(verbatim: folder.name))
            }
        case .cloudKit:
            EmptyView()
        }
    }

}

/// The standing read changes the rows above the storage information. The
/// list supplies its storage rows as content.
private struct LibraryStandingRows: ViewModifier {
    let standing: LibraryStandingRead

    @Environment(\.clockNow)
    private var clockNow

    func body(content: Content) -> some View {
        Group {
            switch standing.status {
            case .loading:
                IosRow(Text("Status")) { IosSpinner().equatable() }
            case .failed(let failure):
                IosRow(
                    Text("Status"),
                    subtitle: Text(verbatim: failure.line),
                    tone: .danger
                )
            case .loaded(let standing):
                IosRow(
                    Text("Status"),
                    value: Text(verbatim: standing.statusLine),
                    tone: standing.statusTone
                )
                if let lastSynced = standing.lastSynced {
                    IosRow(
                        Text("Last synced"),
                        value: Text(
                            verbatim: lastSynced.agoLine(now: CurrentMoment.resolve(clockNow))
                        )
                    )
                }
            }
            content
        }
    }
}

/// The status the bridge last returned for the presented library.
@MainActor
@Observable
private final class LibraryStandingRead {
    private(set) var status: SectionLoad<BridgeLibraryStanding> = .loading

    /// Read how a library with storage stands. A failure shows in place of
    /// its status.
    func load(
        _ libraryId: String,
        using readStanding: @Sendable (String) async throws -> BridgeLibraryStanding
    ) async {
        do {
            let result = try await readStanding(libraryId)
            try Task.checkCancellation()
            status = .loaded(result)
        }
        catch is CancellationError {}
        catch {
            logger.error(
                "Reading how \(libraryId) stands failed: \(String(reflecting: error))"
            )
            guard let failure = DisplayError(error) else { return }
            status = .failed(failure)
        }
    }
}
