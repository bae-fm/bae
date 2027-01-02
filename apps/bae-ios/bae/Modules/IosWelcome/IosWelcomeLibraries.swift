import BaeKit
import BaeKitConcurrency
import BaeKitServices
import BaeKitStore
import BaeKitViews
import IosComponents
import SwiftUI
import os.log

private let logger = Logger.bae("IosWelcomeLibraries")

/// The welcome's first screen: the libraries on this iPhone, each opening on
/// a tap, with its More menu of Details… and Remove…, ending in Add library,
/// which opens a sheet of Scan code and Enter code; an unfinished join this
/// iPhone can't read, with Discard…; and the restore codes saved in iCloud
/// Keychain for libraries not on it, each restoring on a tap, with Delete…
/// in its More menu. An iPhone with none of these shows the larger logo over
/// Scan code and Enter code. While a removal runs, its row shows each step,
/// and nothing else can be opened or added until it ends.
struct IosWelcomeLibraries: View {
    @CountsBody(IosWelcomeLibraries.self)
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
    let onFilesRemain: (BridgeUnfinishedRemoval) -> Void
    let onScanCode: () -> Void
    let onEnterCode: () -> Void
    let onRestoreSaved: (SavedRestoreCode) -> Void

    @Environment(LibrarySetup.self)
    private var setup
    @Environment(LibraryRemovals.self)
    private var removals
    @Environment(BugReports.self)
    private var bugReports

    /// This iPhone's libraries and the restore codes saved for others. A
    /// `WelcomeListingsScope` around the welcome keeps them while another
    /// screen takes its place, and each appearance reads them again.
    @Environment(WelcomeListings.self)
    private var listings
    /// The read of this device's libraries that the failed listing's Retry
    /// started, which a second tap and leaving the screen cancel.
    @State
    private var listingRetry = CancellableTaskSlot()
    @State
    private var removal = ClosedLibraryRemoval()
    @State
    private var details: BridgeLibrary?
    @State
    private var addingLibrary = false
    private var addLibraryDismissal = SheetDismissal()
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
            IosWelcomeLibraryDetails(library: library, readStanding: setup.libraryStanding)
        }
        .environmentSheet(isPresented: $addingLibrary, onDismiss: addLibraryDismissal.didDismiss) {
            IosSheet(
                Text("Add library"),
                end: .cancel,
                height: IosSheetHeight(points: Self.addLibraryHeight)
            ) {
                actions(onSheet: true)
                    .padding(.vertical, ThemeSpace.section)
            }
        }
        .readTaskUntilComplete {
            await listings.load(from: setup)
            askRequested()
        }
        .onDisappear {
            removal.stopCounting()
            listingRetry.cancel()
        }
        .countsLayout(countsBody)
    }

    /// Read this device's libraries again after a failed read, in place of a
    /// read an earlier tap started.
    private func retryListing() {
        listingRetry.replace(counting: setup.unanswered) {
            await listings.loadLocalLibraries(from: setup)
        }
    }

    /// The Add library sheet's height, as the board draws it.
    private static var addLibraryHeight: CGFloat { 240 }

    private func actions(onSheet: Bool) -> IosWelcomeActions {
        IosWelcomeActions(
            onScanCode: { openCode(onScanCode, fromSheet: onSheet) },
            onEnterCode: { openCode(onEnterCode, fromSheet: onSheet) },
            off: removals.isBusy
        )
    }

    /// The next sheet, which can take focus once Add library has closed.
    private func openCode(_ action: @escaping () -> Void, fromSheet: Bool) {
        if fromSheet {
            addLibraryDismissal.close(dismissing: { addingLibrary = false }, then: action)
        }
        else {
            action()
        }
    }

    @ViewBuilder
    private var content: some View {
        switch listings.localLibraries {
        case .loading:
            Color.clear
        case .loaded(let listed)
        where !listed.hasLibraries && unreadableInstallation == nil
            && resumeError == nil && savedCodesShown == false:
            IosWelcomeHome(empty: actions(onSheet: false))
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
            || listings.savedCodes.list.value?.hasEntries == true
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
                ForEach(listings.localLibraries.value?.libraries ?? []) { library in
                    LibraryRow.presenting(
                        library: library,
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
                        .confirmation(
                            .presenting(
                                $discarding,
                                title: Text("Discard the unfinished join?"),
                                message: Text(
                                    "It did not finish, and this iPhone cannot read what it saved. Discarding removes it from this iPhone. The library itself will not change."
                                ),
                                confirm: Text("Discard")
                            ) { libraryId in
                                UnansweredCommand.task(counting: setup.unanswered) {
                                    await onDiscardInstallation(libraryId)
                                }
                            }
                        )
                    }
                    .modifier(LibraryActionAvailability(removals: removals))
                }
                IosRow(
                    Text("Add library"),
                    look: .action,
                    lead: .symbol("plus"),
                    press: .runs { addingLibrary = true }
                )
                .modifier(LibraryActionAvailability(removals: removals))
            }
        }
    }

    /// Ask about the library the open library closed for, now that the
    /// list holds it. A list that failed says so already; one that lacks
    /// the library that just closed is a bug, reported and shown.
    private func askRequested() {
        guard let requested = takeRemovalRequest(),
            let libraries = listings.localLibraries.value?.libraries
        else {
            return
        }
        guard let library = libraries.first(where: { $0.id == requested }) else {
            shownError = DisplayError(
                logger.reportBug(
                    operation: "IosWelcomeLibraries.askRequested",
                    detail: AppBug(
                        "a library closed for removal, and the welcome doesn't list it",
                        localDetail: "the library \(requested)"
                    ),
                    to: bugReports
                )
            )
            return
        }
        removal.ask(library, in: removals)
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
        else if let listing = codes.list.value, listing.hasEntries {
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
                    ForEach(listing.entries, id: \.libraryId) { entry in
                        SavedCodeRow(entry: entry, codes: codes, onRestore: onRestore)
                            .modifier(
                                LibraryActionAvailability(
                                    removals: removals,
                                    action: .savedCodes(codes)
                                )
                            )
                    }
                }
            }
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
    let codes: SavedRestoreCodes
    let onRestore: (SavedRestoreCode) -> Void

    var body: some View {
        IosRow(
            Text(verbatim: title),
            subtitle: Text(verbatim: detail),
            press: press
        ) {
            SavedCodeOptions(entry: entry, title: title, codes: codes)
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
            saved.info.placeLine
        case .unreadable(let libraryId, let reason):
            "\(reason.label) · \(libraryId)"
        }
    }
}

/// A saved code's More menu, holding Delete…, which asks Delete this
/// restore code? from this button while the code's delete waits for the
/// person. It alone reads which delete waits, so the question redraws no
/// row.
private struct SavedCodeOptions: View {
    @CountsBody(SavedCodeOptions.self)
    private var countsBody

    let entry: SavedRestoreEntry
    /// The row's title, which VoiceOver names the menu by.
    let title: String
    let codes: SavedRestoreCodes

    @Environment(LibrarySetup.self)
    private var setup

    var body: some View {
        IosMoreMenu(label: Text("Options for \(title)")) {
            Button {
                codes.askToDelete(entry)
            } label: {
                Text("Delete…")
            }
        }
        .confirmation(
            IosConfirmation(
                Text("Delete this restore code?"),
                message: Text(verbatim: Self.deleteMessage(entry)),
                confirm: Text("Delete"),
                isPresented: Binding(
                    get: { codes.pendingDelete?.libraryId == entry.libraryId },
                    set: { if !$0 { codes.dismissDelete() } }
                )
            ) {
                // The person confirmed; the delete finishes even if the
                // welcome closes meanwhile.
                UnansweredCommand.task(counting: setup.unanswered) {
                    await codes.delete(entry, from: setup)
                }
            }
        )
        .countsLayout(countsBody)
    }

    /// That the code goes from iCloud Keychain on all the person's Apple
    /// devices and nothing else does, naming the library when the code says
    /// which it is for.
    private static func deleteMessage(_ entry: SavedRestoreEntry) -> String {
        switch entry {
        case .readable(let saved):
            switch saved.info.location {
            // A code made before the computer first served the library names no
            // location.
            case .ownComputer, nil:
                String(
                    localized:
                        "This removes the restore code for \(saved.info.name) from iCloud Keychain on all your Apple devices. It does not delete the library, or anything on this iPhone or on the computer that keeps the library."
                )
            case .s3, .dropbox, .oneDrive, .cloudKit, .storageService:
                String(
                    localized:
                        "This removes the restore code for \(saved.info.name) from iCloud Keychain on all your Apple devices. It does not delete the library, or anything on this iPhone or in the cloud."
                )
            }
        case .unreadable:
            String(
                localized:
                    "This removes the restore code from iCloud Keychain on all your Apple devices. It does not delete the library."
            )
        }
    }
}
