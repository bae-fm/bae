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
    private var status: SectionLoad<BridgeLibraryStanding> = .loading

    public init(
        library: BridgeLibrary,
        readStanding:
            @escaping @Sendable (_ libraryId: String) async throws -> BridgeLibraryStanding
    ) {
        self.library = library
        self.readStanding = readStanding
    }
    @Environment(\.currentMoment)
    private var now

    private var storage: BridgeStorageLocation? {
        if case .openable(let storage) = library.state { return storage }
        return nil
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
                    IosList {
                        rows
                    }
                }
            }
        }
        .task { await load() }
        .countsLayout(countsBody)
    }

    @ViewBuilder
    private var rows: some View {
        if let storage {
            switch status {
            case .loading:
                IosRow(Text("Status")) { IosSpinner() }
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
                        value: Text(verbatim: lastSynced.agoLine(now: now))
                    )
                }
            }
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
        else {
            IosRow(Text("Status"), value: Text("Not synced"))
        }
    }

    /// Read how a library with storage stands. A failure shows in place of
    /// its status.
    private func load() async {
        guard storage != nil else { return }
        do {
            status = .loaded(try await readStanding(library.id))
        }
        catch is CancellationError {}
        catch {
            logger.error(
                "Reading how \(library.id) stands failed: \(String(reflecting: error))"
            )
            guard let failure = DisplayError(error) else { return }
            status = .failed(failure)
        }
    }
}
