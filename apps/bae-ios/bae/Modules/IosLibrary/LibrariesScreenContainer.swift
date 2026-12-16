import BaeKit
import BaeKitConcurrency
import BaeKitServices
import BaeKitViews
import IosComponents
import IosServices
import IosWelcome
import SwiftUI
import os.log

private let logger = Logger.bae("LibrariesScreenContainer")

/// The Libraries screen: one row for each library on this iPhone, with the
/// storage provider and account it is in; a tap on another opens it in place
/// of the open one. Each row's More menu holds Details…, which shows the
/// library's details in a sheet, and Remove…, which asks first, as the
/// welcome's rows do; removing the open library closes it first and returns
/// to the welcome, which asks there.
public struct LibrariesScreenContainer: View {
    @CountsBody(LibrariesScreenContainer.self)
    private var countsBody

    let back: Text

    @Environment(\.sessionActions)
    private var actions
    @Environment(LibrarySetup.self)
    private var setup
    @Environment(LibraryRemovals.self)
    private var removals
    @Environment(ConfigStore.self)
    private var configStore
    @State
    private var listing = LibrariesListing()
    @State
    private var details: BridgeLibrary?
    @State
    private var removal = ClosedLibraryRemoval()
    /// A removal that left the store but not this iPhone's files for it,
    /// which bae's next start finishes deleting.
    @State
    private var filesRemain: DisplayError?

    public init(back: Text) {
        self.back = back
    }

    public var body: some View {
        IosScreen(
            Text("Libraries"),
            back: back,
            liveTrailing: {
                EmptyView()
            },
            liveContent: {
                rows
            }
        )
        .libraryRemovalAlerts(
            removal: removal,
            removals: removals,
            relist: { await listing.load(using: actions) },
            onFilesRemain: { error in
                filesRemain = error.map {
                    DisplayError(line: FailedStep.removal.title, detail: $0.detailText)
                }
            }
        )
        .failureAlert($filesRemain)
        .environmentSheet(item: $details) { library in
            LibraryDetailsSheet(library: library, readStanding: setup.libraryStanding)
        }
        .task { await listing.load(using: actions) }
        .onDisappear {
            listing.cancelRetry()
            removal.stopCounting()
        }
        .countsLayout(countsBody)
    }

    /// Ask to remove `library`: the open library closes first, and the
    /// welcome asks; any other is counted and asked about here.
    private func remove(_ library: BridgeLibrary) {
        if library.id == configStore.config.libraryId {
            actions.leaveLibrary()
        }
        else {
            removal.ask(library, in: removals)
        }
    }

    @ViewBuilder
    private var rows: some View {
        switch listing.read {
        case .loading:
            EmptyView()
        case .failed(let error):
            GeometryReader { screen in
                DetailReadFailure(
                    title: Text("Could not load your libraries"),
                    error: error,
                    retry: { listing.retry(using: actions) }
                )
                .environment(\.iosScreenRemainingHeight, screen.size.height)
            }
        case .loaded(let listed):
            ScrollView {
                IosSection {
                    IosList.liveRows {
                        ForEach(listed.libraries) { library in
                            LibraryRow.presenting(
                                library: library,
                                subtitle: Text(verbatim: line(library)),
                                opens: true,
                                removals: removals,
                                actions: LibraryRowActions(
                                    removal: removal,
                                    onOpen: actions.switchLibrary,
                                    onDetails: { details = $0 },
                                    onRemove: remove
                                )
                            )
                        }
                    }
                }
            }
        }
    }

    /// What a library's row says under its name: why it can't open, or the
    /// provider and account it is in.
    private func line(_ library: BridgeLibrary) -> String {
        switch library.state {
        case .openable(let storage?):
            return storage.accountLine
        case .openable(nil):
            return localizedCloudProviderName(provider: nil)
        case .unreadable, .nameUnreadable, .replacementUnfinished,
            .deletionUnfinished:
            guard let line = library.stateLine else {
                preconditionFailure("a library that can't open says why")
            }
            return line
        }
    }
}

/// The result of listing the libraries and the Retry task that can replace it.
@MainActor
@Observable
private final class LibrariesListing {
    @Observable
    final class Listed {
        var libraries: [BridgeLibrary]

        init(_ libraries: [BridgeLibrary]) {
            self.libraries = libraries
        }
    }

    private(set) var read: SectionLoad<Listed> = .loading
    @ObservationIgnored
    private let retryRead = CancellableTaskSlot()

    func load(using actions: SessionActions) async {
        do {
            let libraries = try await actions.listLibraries()
            try Task.checkCancellation()
            if case .loaded(let listed) = read {
                if listed.libraries != libraries {
                    listed.libraries = libraries
                }
            }
            else {
                read = .loaded(Listed(libraries))
            }
        }
        catch is CancellationError {
            return
        }
        catch {
            logger.error("Failed to list libraries: \(String(reflecting: error))")
            guard let shown = DisplayError(error) else { return }
            read = .failed(shown)
        }
    }

    func retry(using actions: SessionActions) {
        retryRead.replace { await self.load(using: actions) }
    }

    func cancelRetry() {
        retryRead.cancel()
    }
}
