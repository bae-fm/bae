import BaeKit
import SwiftUI
import os.log

private let logger = Logger.bae("LibraryRows")

/// What a library's row offers beyond opening it: Details…, for a library
/// that opens, and Remove….
struct LibraryRowActions {
    let onDetails: (BridgeLibrary) -> Void
    let onRemove: (BridgeLibrary) -> Void
}

/// One library on this iPhone, where the welcome and the Libraries screen
/// list them: its name, and under it `subtitle` or, in red, why it doesn't
/// open, with its More menu of Details…, for a library that opens, and
/// Remove…; a library whose name can't be read has Remove… alone, a button
/// at the row's end. A tap runs `press`. While counting or removing opens
/// the library, the step the open runs shows under the name, then the
/// steps the removal runs, with a spinner in place of the menu; `off` dims
/// the row while another library's removal runs.
struct LibraryRow: View {
    let library: BridgeLibrary
    var subtitle: Text?
    let press: IosRowPress?
    let off: Bool
    let opening: LatestSource<BridgeOpenProgress>?
    let removing: LatestSource<BridgeClosingProgress>?
    let actions: LibraryRowActions

    var body: some View {
        if isRunning {
            running
        }
        else {
            IosRow(
                Text(verbatim: library.title),
                subtitle: library.stateLine.map { Text(verbatim: $0) } ?? subtitle,
                tone: library.stateLine == nil ? nil : .danger,
                press: press,
                off: off
            ) {
                if case .nameUnreadable = library.state {
                    IosButton(Text("Remove…"), kind: .plain) {
                        actions.onRemove(library)
                    }
                }
                else {
                    IosMoreMenu {
                        if library.isOpenable {
                            Button {
                                actions.onDetails(library)
                            } label: {
                                Text("Details…")
                            }
                        }
                        Button {
                            actions.onRemove(library)
                        } label: {
                            Text("Remove…")
                        }
                    }
                }
            }
        }
    }

    private var isRunning: Bool { opening != nil || removing != nil }

    /// The row while counting or removing runs: the removal's step, else
    /// the open's, else what the row waits on, as words alone under the
    /// name, with a spinner where the menu was.
    private var running: some View {
        HStack(spacing: ThemeSpace.group) {
            VStack(alignment: .leading, spacing: 0) {
                Text(verbatim: library.title)
                    .themeText(.body)
                    .foregroundStyle(Theme.textPrimary)
                IosProgressContainer(steps: removing, look: .note) {
                    IosProgressContainer(steps: opening, look: .note) {
                        Text(removing == nil ? "Opening the library…" : "Leaving the library…")
                            .themeText(.detail)
                            .foregroundStyle(Theme.textSecondary)
                    }
                }
            }
            .frame(maxWidth: .infinity, alignment: .leading)
            IosSpinner()
                .frame(minWidth: ThemeSize.hitTarget, minHeight: ThemeSize.hitTarget)
        }
        .padding(.vertical, ThemeSpace.fieldInset)
        .padding(.horizontal, ThemeSpace.edge)
        .frame(minHeight: ThemeSize.hitTarget)
        .accessibilityElement(children: .combine)
    }
}

/// A library the person is asked to remove, with what removing it loses.
struct PendingRemoval: Identifiable {
    let library: BridgeLibrary
    let loss: RemovalLoss

    var id: String { library.id }
}

/// Removing a library that isn't open from where libraries are listed,
/// through the process's removals: counting what removing it would lose
/// before asking (`onAsk`), removing it once the person confirmed, and
/// running again what a failed removal stopped at, listing the libraries
/// again (`relist`) after each removal. A removal that left the store but
/// not this iPhone's files for it goes to `onFilesRemain`.
@MainActor
struct ClosedLibraryRemoval {
    let removals: LibraryRemovals
    let relist: () async -> Void
    let onAsk: (PendingRemoval) -> Void
    let onFilesRemain: (DisplayError?) -> Void

    /// Read what removing `library` would lose, then ask. A library that
    /// opens is opened to count and closed again; one that can't open loses
    /// what it hasn't sent, uncounted. A failed count shows as the
    /// removals' failure.
    func ask(_ library: BridgeLibrary) {
        Task {
            guard let loss = await removals.loss(closedLibrary: library) else {
                return
            }
            onAsk(PendingRemoval(library: library, loss: loss))
        }
    }

    /// Remove the library once the person confirmed what it loses.
    func remove(_ confirmed: PendingRemoval) {
        Task {
            await withCheckedContinuation { finished in
                removals.remove(
                    closedLibrary: confirmed.library,
                    losing: confirmed.loss
                ) {
                    finished.resume()
                }
            }
            await relist()
            if removals.failed == nil, let unfinished = removals.unfinishedError {
                onFilesRemain(unfinished)
            }
        }
    }

    /// Run again what `failed` stopped at: the count, the removal the person
    /// confirmed, or the finishing of one that stopped partway.
    func retry(_ failed: FailedRemoval) {
        removals.dismissFailure()
        switch failed.retry {
        case .ask:
            ask(failed.library)
        case .remove(let loss):
            remove(PendingRemoval(library: failed.library, loss: loss))
        case .finish:
            Task {
                await withCheckedContinuation { finished in
                    removals.finishRemoving(library: failed.library) {
                        finished.resume()
                    }
                }
                await relist()
            }
        }
    }
}

/// The alerts of removing a library from where libraries are listed: the
/// question, led by "Unsent changes will be lost" when this iPhone holds
/// some, and the failure of the count before it or of the removal, with
/// Retry when making the same call again can get past it.
struct LibraryRemovalAlerts: View {
    @Binding
    var pending: PendingRemoval?
    let failed: FailedRemoval?
    let onRemove: (PendingRemoval) -> Void
    let onRetry: (FailedRemoval) -> Void
    let onDismissFailure: () -> Void

    var body: some View {
        if let failed {
            failure(failed)
        }
        else if let pending {
            question(pending)
        }
    }

    private func question(_ pending: PendingRemoval) -> some View {
        IosAlert(
            Text("Remove \(pending.library.title) from this iPhone?"),
            message: Text(message(pending.loss)),
            isPresented: Binding(
                get: { self.pending != nil },
                set: { if !$0 { self.pending = nil } }
            ),
            buttons: [
                IosAlertButton(Text("Cancel")),
                // Removing loses nothing, since the library stays in the
                // cloud, so it is the accent's preferred button.
                IosAlertButton(Text("Remove"), preferred: true) {
                    onRemove(pending)
                },
            ]
        ) {
            if case .counted(holdsUnsent: true) = pending.loss {
                IosNotice(
                    Text("Unsent changes will be lost"),
                    tone: .warning,
                    look: .quiet
                )
            }
        }
    }

    /// What removing loses: nothing in the cloud, or, for a library that
    /// can't open, whatever this iPhone hadn't sent, uncounted.
    private func message(_ loss: RemovalLoss) -> LocalizedStringKey {
        switch loss {
        case .counted:
            "The library will remain in the cloud and on your other devices."
        case .uncounted:
            "This library cannot be opened, so any changes on this iPhone that were not sent are lost. Its copy on this iPhone is deleted; if the library is kept in the cloud, it stays there."
        }
    }

    @ViewBuilder
    private func failure(_ failed: FailedRemoval) -> some View {
        let isPresented = Binding(
            get: { self.failed != nil },
            set: { if !$0 { onDismissFailure() } }
        )
        if failed.error.offersRetry {
            IosAlert(
                Text("Could not remove \(failed.library.title)"),
                message: Text(verbatim: failed.error.line),
                isPresented: isPresented,
                buttons: [
                    IosAlertButton(Text("Cancel")),
                    IosAlertButton(Text("Retry"), preferred: true) {
                        onRetry(failed)
                    },
                ]
            )
        }
        else {
            IosAlert(
                Text("Could not remove \(failed.library.title)"),
                message: Text(verbatim: failed.error.line),
                isPresented: isPresented,
                buttons: [IosAlertButton(Text("OK"), preferred: true)]
            )
        }
    }
}

/// A library in a sheet titled with its name, with Done: how it stands with
/// its storage, when it last synced, and where it is stored. The bridge
/// answers from the open library's live sync status, or for one that isn't
/// open reads it as this iPhone last knew it, without opening it. A library
/// with no storage says it isn't synced.
struct LibraryDetailsSheet: View {
    let library: BridgeLibrary
    let readStanding: @Sendable (_ libraryId: String) async throws -> BridgeLibraryStanding

    @State
    private var status: SectionLoad<BridgeLibraryStanding> = .loading
    @Environment(\.currentMoment)
    private var now

    private var storage: BridgeStorageLocation? {
        if case .openable(let storage) = library.state { return storage }
        return nil
    }

    var body: some View {
        IosSheet(Text(verbatim: library.title), end: .done) {
            ScrollView {
                IosSection {
                    IosList {
                        rows
                    }
                }
            }
        }
        .task { await load() }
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
