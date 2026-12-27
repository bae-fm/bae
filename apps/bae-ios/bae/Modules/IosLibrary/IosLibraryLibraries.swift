import BaeKit
import BaeKitConcurrency
import BaeKitServices
import BaeKitStore
import BaeKitViews
import IosComponents
import IosServices
import IosWelcome
import SwiftUI

/// The Libraries screen: one row for each library on this iPhone, with the
/// storage provider and account it is in; a tap on another opens it in place
/// of the open one. Each row's More menu holds Details…, which shows the
/// library's details in a sheet, and Remove…, which asks first, as the
/// welcome's rows do; removing the open library closes it first and returns
/// to the welcome, which asks there.
public struct IosLibraryLibraries: View {
    @CountsBody(IosLibraryLibraries.self)
    private var countsBody

    let back: Text

    @Environment(\.sessionActions)
    private var actions
    @Environment(LibrarySetup.self)
    private var setup
    @Environment(LibraryRemovals.self)
    private var removals
    @Environment(\.commandCount)
    private var commandCount
    @State
    private var listing = LibraryListing()
    @State
    private var retryRead = CancellableTaskSlot()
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
        IosScreen(Text("Libraries"), back: back) {
            LibrariesContents(
                listing: listing,
                removals: removals,
                actions: LibraryRowActions(
                    removal: removal,
                    onOpen: actions.switchLibrary,
                    onDetails: { details = $0 },
                    onRemove: remove
                ),
                retry: {
                    retryRead.replace(counting: commandCount) {
                        await listing.load(using: actions.listLibraries)
                    }
                }
            )
        }
        .libraryRemovalAlerts(
            removal: removal,
            removals: removals,
            relist: { await listing.load(using: actions.listLibraries) },
            onFilesRemain: { removal in
                filesRemain = DisplayError(removal.error)
                    .map {
                        DisplayError(line: FailedStep.removal.title, detail: $0.detailText)
                    }
            }
        )
        .failureAlert($filesRemain)
        .environmentSheet(item: $details) { library in
            IosWelcomeLibraryDetails(library: library, readStanding: setup.libraryStanding)
        }
        .task { await listing.load(using: actions.listLibraries) }
        .onDisappear {
            retryRead.cancel()
            removal.stopCounting()
        }
        .countsLayout(countsBody)
    }

    /// Ask to remove `library`: the open library closes first, and the
    /// welcome asks; any other is counted and asked about here.
    private func remove(_ library: BridgeLibrary) {
        if library.isActive {
            actions.leaveLibrary()
        }
        else {
            removal.ask(library, in: removals)
        }
    }
}
private struct LibrariesContents: View {
    @CountsBody(LibrariesContents.self)
    private var countsBody

    let listing: LibraryListing
    let removals: LibraryRemovals
    let actions: LibraryRowActions
    let retry: () -> Void

    var body: some View {
        Group {
            switch listing.read {
            case .loading:
                EmptyView()
            case .failed(let error):
                GeometryReader { _ in
                    ScrollView {
                        DetailReadFailure(
                            title: Text("Could not load your libraries"),
                            error: error,
                            retry: retry
                        )
                    }
                    .iosFillsScrollView()
                }
            case .loaded(let listed):
                ScrollView {
                    IosSection {
                        IosList {
                            ListedLibraryRows(listed: listed, removals: removals, actions: actions)
                        }
                    }
                }
            }
        }
        .countsLayout(countsBody)
    }
}

private struct ListedLibraryRows: View {
    @CountsBody(ListedLibraryRows.self)
    private var countsBody

    let listed: LibraryListing.Listed
    let removals: LibraryRemovals
    let actions: LibraryRowActions

    var body: some View {
        ForEach(listed.libraries) { library in
            LibraryRow.presenting(
                library: library,
                subtitle: Text(verbatim: line(library)),
                removals: removals,
                actions: actions
            )
        }
        .countsLayout(countsBody)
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
