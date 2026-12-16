import BaeKit
import BaeKitServices
import BaeKitViews
import IosComponents
import SwiftUI
import os.log

private let logger = Logger.bae("WelcomeHome")

/// The welcome's first screen: the libraries on this iPhone, each opening on
/// a tap, with its More menu of Details… and Remove…, ending in Add library,
/// which opens a sheet of Scan code and Enter code; an unfinished join this
/// iPhone can't read, with Discard…; and the restore codes saved in iCloud
/// Keychain for libraries not on it, each restoring on a tap, with Delete…
/// in its More menu. An iPhone with none of these shows the larger logo over
/// Scan code and Enter code. While a removal runs, its row shows each step,
/// and nothing else can be opened or added until it ends.
struct WelcomeHome: View {
    @CountsBody(WelcomeHome.self)
    private var countsBody

    /// Takes the library to ask about removing once the list shows it,
    /// after the open library closed for that; nil when none waits.
    let takeRemovalRequest: () -> String?
    /// The library whose unfinished join or restore on this iPhone can't be
    /// read, listed as a row that offers to discard it.
    let unreadableInstallation: String?
    /// Why listing the joins or restores under way failed.
    let resumeError: DisplayError?
    let onDiscardInstallation: (String) async -> Void
    let onOpen: (BridgeLibrary) -> Void
    /// A removal left the store but not this iPhone's files for it.
    let onFilesRemain: (DisplayError?) -> Void
    let onScanCode: () -> Void
    let onEnterCode: () -> Void
    let onRestoreSaved: (SavedRestoreCode) -> Void

    @Environment(LibrarySetup.self)
    private var setup
    @Environment(LibraryRemovals.self)
    private var removals
    @Environment(BugReports.self)
    private var bugReports

    @State
    private var listings = WelcomeListings()
    /// The read of this device's libraries that the failed listing's Retry
    /// started, which a second tap and leaving the screen cancel.
    @State
    private var listingRetry: Task<Void, Never>?
    @State
    private var removal = ClosedLibraryRemoval()
    @State
    private var details: BridgeLibrary?
    @State
    private var addingLibrary = false
    /// The row the person chose on the Add library sheet, which opens what
    /// it names once the sheet has closed: Enter code's field, which takes
    /// the focus as its sheet opens, loses it when its sheet opens while
    /// this one still closes.
    @State
    private var addLibraryChoice: AddLibraryChoice?
    /// The unreadable unfinished join the person is asked to discard.
    @State
    private var discarding: String?
    @State
    private var shownError: DisplayError?

    var body: some View {
        IosScreen {
            content
        }
        .libraryRemovalAlerts(
            removal: removal,
            removals: removals,
            relist: { await listings.load(from: setup) },
            onFilesRemain: onFilesRemain
        )
        .failureAlert($shownError)
        .environmentSheet(item: $details) { library in
            LibraryDetailsSheet(library: library, readStanding: setup.libraryStanding)
        }
        .environmentSheet(isPresented: $addingLibrary, onDismiss: openAddLibraryChoice) {
            IosSheet(
                Text("Add library"),
                end: .cancel,
                height: IosSheetHeight(points: Self.addLibraryHeight)
            ) {
                actions
                    .padding(.vertical, ThemeSpace.section)
            }
        }
        .confirmationDialog(
            Text("Discard the unfinished join?"),
            isPresented: Binding(
                get: { discarding != nil },
                set: { if !$0 { discarding = nil } }
            ),
            titleVisibility: .visible,
            presenting: discarding
        ) { libraryId in
            Button(role: .destructive) {
                Task { await onDiscardInstallation(libraryId) }
            } label: {
                Text("Discard")
            }
        } message: { _ in
            Text(
                "It did not finish, and this iPhone cannot read what it saved. Discarding removes it from this iPhone. The library in the cloud is not touched."
            )
        }
        .task {
            await listings.load(from: setup)
            askRequested()
        }
        .onDisappear {
            removal.stopCounting()
            listingRetry?.cancel()
        }
        .countsLayout(countsBody)
    }

    /// Read this device's libraries again after a failed read, in place of a
    /// read an earlier tap started.
    private func retryListing() {
        listingRetry?.cancel()
        listingRetry = Task { await listings.loadLocalLibraries(from: setup) }
    }

    /// The Add library sheet's height, as the board draws it.
    private static var addLibraryHeight: CGFloat { 240 }

    private var actions: IosWelcomeActions {
        IosWelcomeActions(
            onScanCode: { choose(.scanCode) },
            onEnterCode: { choose(.enterCode) },
            off: isBusy
        )
    }

    private enum AddLibraryChoice {
        case scanCode
        case enterCode
    }

    /// Closes the Add library sheet, which then opens `choice`.
    private func choose(_ choice: AddLibraryChoice) {
        addLibraryChoice = choice
        addingLibrary = false
    }

    /// Opens what the person chose on the Add library sheet, now that it has
    /// closed; Cancel chose nothing.
    private func openAddLibraryChoice() {
        let choice = addLibraryChoice
        addLibraryChoice = nil
        switch choice {
        case .scanCode: onScanCode()
        case .enterCode: onEnterCode()
        case nil: break
        }
    }

    private var isBusy: Bool {
        removals.removing != nil || removals.opening != nil
    }

    @ViewBuilder
    private var content: some View {
        switch listings.localLibraries {
        case .loading:
            Color.clear
        case .loaded(let libraries)
        where libraries.isEmpty && unreadableInstallation == nil
            && resumeError == nil && savedCodesShown == false:
            IosWelcomeHome(empty: actions)
        case .loaded, .failed:
            IosWelcomeHome {
                if let resumeError {
                    IosNotice(Text(verbatim: resumeError.line), tone: .danger)
                        .padding(.horizontal, ThemeSpace.edge)
                        .padding(.top, ThemeSpace.section)
                }
                librariesSection
            } children: {
                SavedCodesSection(
                    codes: listings.savedCodes,
                    removals: removals,
                    onRestore: onRestoreSaved
                )
            }
        }
    }

    /// Whether the saved codes, or the failure to read them, show.
    private var savedCodesShown: Bool {
        listings.savedCodes.list.failure != nil
            || listings.savedCodes.list.value?.isEmpty == false
    }

    private var librariesSection: some View {
        IosSection(Text("Your libraries")) {
            if let failure = listings.localLibraries.failure {
                IosNotice(
                    Text("Could not load your libraries"),
                    subtitle: Text(verbatim: failure.line),
                    tone: .danger,
                    primary: failure.offersRetry
                        ? IosNoticeButton(label: Text("Retry"), action: retryListing)
                        : nil
                )
                .padding(.bottom, ThemeSpace.related)
            }
            IosList {
                ForEach(listings.localLibraries.value ?? []) { library in
                    LibraryRow.presenting(
                        library: library,
                        opens: library.offersOpen,
                        removals: removals,
                        actions: LibraryRowActions(
                            removal: removal,
                            onOpen: onOpen,
                            onDetails: { details = $0 },
                            onRemove: { removal.ask($0, in: removals) }
                        )
                    )
                }
                if let unreadableInstallation {
                    IosRow(
                        Text("Unfinished join that cannot be read"),
                        subtitle: Text(verbatim: unreadableInstallation)
                    ) {
                        IosButton(Text("Discard…"), kind: .plain) {
                            discarding = unreadableInstallation
                        }
                    }
                    .modifier(LibraryRemovalDisabled(removals: removals))
                }
                IosRow(
                    Text("Add library"),
                    look: .action,
                    lead: .symbol("plus"),
                    press: .runs { addingLibrary = true }
                )
                .modifier(LibraryRemovalDisabled(removals: removals))
            }
        }
    }

    /// Ask about the library the open library closed for, now that the
    /// list holds it. A list that failed says so already; one that lacks
    /// the library that just closed is a bug, reported and shown.
    private func askRequested() {
        guard let requested = takeRemovalRequest(),
            let libraries = listings.localLibraries.value
        else {
            return
        }
        guard let library = libraries.first(where: { $0.id == requested }) else {
            let detail =
                "the library \(requested) closed for removal, and the welcome doesn't list it"
            logger.error("\(detail)")
            bugReports.report(operation: "WelcomeHome.askRequested", detail: detail)
            shownError = DisplayError(
                line: localizedCoreString("core.error.category.internal"),
                detail: detail
            )
            return
        }
        removal.ask(library, in: removals)
    }
}

/// Disables a welcome action while a library opens to count unsent changes
/// or leaves the store.
private struct LibraryRemovalDisabled: ViewModifier {
    let removals: LibraryRemovals
    var alsoDisabled = false

    func body(content: Content) -> some View {
        let busy = alsoDisabled || removals.removing != nil || removals.opening != nil
        content
            .disabled(busy)
            .opacity(busy ? ThemeOpacity.off : 1)
    }
}

/// The restore codes saved in iCloud Keychain for libraries not on this
/// iPhone, each restoring on a tap, with Delete… in its More menu, which
/// asks first; or why they could not be read.
private struct SavedCodesSection: View {
    @CountsBody(SavedCodesSection.self)
    private var countsBody

    let codes: SavedRestoreCodes
    let removals: LibraryRemovals
    let onRestore: (SavedRestoreCode) -> Void

    @Environment(LibrarySetup.self)
    private var setup

    var body: some View {
        content
            .confirmationDialog(
                Text("Delete this restore code?"),
                isPresented: Binding(
                    get: { codes.pendingDelete != nil },
                    set: { if !$0 { codes.dismissDelete() } }
                ),
                titleVisibility: .visible,
                presenting: codes.pendingDelete
            ) { entry in
                Button(role: .destructive) {
                    // The person confirmed; the delete finishes even if the
                    // welcome closes meanwhile.
                    Task { await codes.delete(entry, from: setup) }
                } label: {
                    Text("Delete")
                }
            } message: { entry in
                Text(verbatim: Self.deleteMessage(entry))
            }
            .countsLayout(countsBody)
    }

    @ViewBuilder
    private var content: some View {
        if let failure = codes.list.failure {
            IosNotice(
                Text("Could not read restore codes from your keychain"),
                subtitle: Text(verbatim: failure.line),
                tone: .danger
            )
            .padding(.horizontal, ThemeSpace.edge)
            .padding(.top, ThemeSpace.section)
        }
        else if let entries = codes.list.value, !entries.isEmpty {
            IosSection(
                Text("Saved in iCloud Keychain"),
                note: Text(
                    "Restore codes your other Apple devices saved. Tap a library to restore it on this iPhone."
                )
            ) {
                if let deleteError = codes.deleteError {
                    IosNotice(
                        Text("Could not delete the restore code"),
                        subtitle: Text(verbatim: deleteError.line),
                        tone: .danger
                    )
                    .padding(.bottom, ThemeSpace.related)
                }
                IosList {
                    ForEach(entries, id: \.libraryId) { entry in
                        SavedCodeRow(
                            entry: entry,
                            onRestore: onRestore,
                            onDelete: { codes.askToDelete(entry) }
                        )
                        .modifier(
                            LibraryRemovalDisabled(
                                removals: removals,
                                alsoDisabled: codes.deletingLibraryId != nil
                            )
                        )
                    }
                }
            }
        }
    }

    /// That the code goes from iCloud Keychain on all the person's Apple
    /// devices and nothing else does, naming the library when the code says
    /// which it is for.
    private static func deleteMessage(_ entry: SavedRestoreEntry) -> String {
        switch entry {
        case .readable(let saved):
            String(
                localized:
                    "This removes the restore code for \(saved.info.name) from iCloud Keychain on all your Apple devices. It does not delete the library, or anything on this iPhone or in the cloud."
            )
        case .unreadable:
            String(
                localized:
                    "This removes the restore code from iCloud Keychain on all your Apple devices. It does not delete the library, or anything on this iPhone or in the cloud."
            )
        }
    }
}

/// One saved restore code: a readable code shows the library's name over
/// its provider and account, and restores on a tap; one bae can't read says
/// why, with its library id. Both end in a More menu holding Delete…,
/// which VoiceOver names by the row's title.
private struct SavedCodeRow: View {
    @CountsBody(SavedCodeRow.self)
    private var countsBody

    let entry: SavedRestoreEntry
    let onRestore: (SavedRestoreCode) -> Void
    let onDelete: () -> Void

    var body: some View {
        IosRow(
            Text(verbatim: title),
            subtitle: Text(verbatim: detail),
            press: press
        ) {
            IosMoreMenu(label: Text("Options for \(title)")) {
                Button(action: onDelete) {
                    Text("Delete…")
                }
            }
        }
        .countsLayout(countsBody)
    }

    private var press: IosRowPress? {
        guard case .readable(let saved) = entry else { return nil }
        return .runs { onRestore(saved) }
    }

    private var title: String {
        switch entry {
        case .readable(let saved): saved.info.name
        case .unreadable: String(localized: "Restore code cannot be used")
        }
    }

    private var detail: String {
        switch entry {
        case .readable(let saved):
            saved.info.location.accountLabel.map {
                "\(saved.info.location.displayName) · \($0)"
            } ?? saved.info.location.accountLine
        case .unreadable(let libraryId, let reason):
            "\(reason.label) · \(libraryId)"
        }
    }
}
