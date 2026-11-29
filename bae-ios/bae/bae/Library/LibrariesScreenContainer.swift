import BaeKit
import SwiftUI
import os.log

private let logger = Logger.bae("LibrariesScreenContainer")

/// The Libraries screen: one row for each library on this iPhone, with the
/// storage provider and account it is in; a tap on another opens it in place
/// of the open one. Each row's More menu holds Details…, which shows the
/// library's details in a sheet, and Remove…, which asks first, as the
/// welcome's rows do; removing the open library closes it first and returns
/// to the welcome, which asks there.
struct LibrariesScreenContainer: View {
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
    private var read = Read.reading
    /// The read Retry started.
    @State
    private var retryRead = CancellableTaskSlot()
    @State
    private var details: BridgeLibrary?
    @State
    private var pending: PendingRemoval?
    /// The count of what removing a library would lose, before the
    /// question; leaving the screen stops it.
    @State
    private var counting = CancellableTaskSlot()
    /// A removal that left the store but not this iPhone's files for it,
    /// which bae's next start finishes deleting.
    @State
    private var filesRemain: DisplayError?

    /// The screen's read of the libraries: not back yet, the libraries, or
    /// why it failed.
    private enum Read {
        case reading
        case listed([BridgeLibrary])
        case failed(DisplayError)
    }

    var body: some View {
        IosScreen(Text("Libraries"), back: back) {
            switch read {
            case .reading:
                EmptyView()
            case .failed(let error):
                GeometryReader { screen in
                    DetailReadFailure(
                        title: Text("Could not load your libraries"),
                        error: error,
                        retry: { retryRead.replace { await list() } }
                    )
                    .environment(\.iosScreenRemainingHeight, screen.size.height)
                }
            case .listed(let libraries):
                ScrollView {
                    IosSection {
                        IosList {
                            ForEach(libraries) { library in
                                LibraryRow(
                                    library: library,
                                    subtitle: Text(verbatim: line(library)),
                                    press: .runs { actions.switchLibrary(library) },
                                    off: isBusy,
                                    opening: removals.opening?.libraryId == library.id
                                        ? removals.opening?.progress.steps : nil,
                                    removing: removals.removing?.libraryId == library.id
                                        ? removals.removing?.steps.steps : nil,
                                    actions: LibraryRowActions(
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
        .overlay {
            LibraryRemovalAlerts(
                pending: $pending,
                removals: removals,
                onRemove: { confirmed in Task { await removal.remove(confirmed) } },
                onRetry: { removal.retry($0, ask: ask) }
            )
        }
        .failureAlert($filesRemain)
        .sheet(item: $details) { library in
            LibraryDetailsSheet(library: library, readStanding: setup.libraryStanding)
                .presentationDetents([.medium, .large])
        }
        .task { await list() }
        .onDisappear {
            retryRead.cancel()
            counting.cancel()
        }
    }

    private var isBusy: Bool {
        removals.removing != nil || removals.opening != nil
    }

    private var removal: ClosedLibraryRemoval {
        ClosedLibraryRemoval(
            removals: removals,
            relist: { await list() },
            onFilesRemain: { error in
                filesRemain = error.map {
                    DisplayError(line: FailedStep.removal.title, detail: $0.detailText)
                }
            }
        )
    }

    /// Ask to remove `library`: the open library closes first, and the
    /// welcome asks; any other is counted and asked about here.
    private func remove(_ library: BridgeLibrary) {
        if library.id == configStore.config.libraryId {
            actions.leaveLibrary()
        }
        else {
            ask(library)
        }
    }

    /// Count what removing `library` would lose, then ask.
    private func ask(_ library: BridgeLibrary) {
        counting.replace {
            if let asked = await removal.ask(library) {
                pending = asked
            }
        }
    }

    private func list() async {
        do {
            let libraries = try await actions.listLibraries()
            try Task.checkCancellation()
            read = .listed(libraries)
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
