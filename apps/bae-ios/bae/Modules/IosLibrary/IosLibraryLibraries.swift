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
/// to the welcome, which asks there. A removal that left files asks whether
/// to finish it, and the finishing's steps take the list's place while it
/// runs.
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
            relist: { await listing.load(using: actions.listLibraries) }
        )
        .modifier(FilesRemainAlert(removals: removals))
        .environmentSheet(item: $details) { library in
            IosWelcomeLibraryDetails(library: library, readStanding: setup.libraryStanding)
        }
        .readTaskUntilComplete { await listing.load(using: actions.listLibraries) }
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

/// The dialog about files a removal left: why, with Retry and Cancel when
/// another try can work, and OK alone otherwise. It waits while the finishing
/// runs, and `LibraryRemovals` keeps whether the person closed it, so a
/// Libraries screen opened again says how a try ended.
private struct FilesRemainAlert: ViewModifier {
    @CountsBody(FilesRemainAlert.self)
    private var countsBody

    let removals: LibraryRemovals

    func body(content: Content) -> some View {
        // swiftlint:disable:next redundant_discardable_let
        let _ = countsBody
        content.overlay {
            if let reason = removals.unfinishedError, !removals.isRetrying,
                !removals.unfinishedDismissed
            {
                FailureAlert(
                    reason,
                    title: FailedStep.removal.title,
                    retry: removals.unfinished?.canRetry == true
                        ? { removals.retryUnfinished() } : nil,
                    isPresented: Binding(
                        get: { true },
                        set: { if !$0 { removals.dismissUnfinished() } }
                    )
                )
            }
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
            // While removals finish, no library can be opened or removed.
            if let finishing = removals.finishing {
                IosProgressContainer(steps: finishing.steps) {
                    IosSpinner(LoadingWork.removing.title)
                        .frame(maxWidth: .infinity)
                }
                .centredAsAWait()
            }
            else {
                libraries
            }
        }
        .countsLayout(countsBody)
    }

    @ViewBuilder
    private var libraries: some View {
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
        case .unreadable, .nameUnreadable, .resetUnfinished,
            .restoreUnfinished, .deletionUnfinished:
            guard let line = library.stateLine else {
                preconditionFailure("a library that can't open says why")
            }
            return line
        }
    }
}
