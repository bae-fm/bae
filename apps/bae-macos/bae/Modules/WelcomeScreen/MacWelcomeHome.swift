import BaeKit
import BaeKitConcurrency
import BaeKitServices
import BaeKitStore
import BaeKitViews
import MacComponents
import MacServices
import SwiftUI

/// The first screen: open a library on this device, restore one from a code
/// saved in iCloud Keychain, create one, or scan or enter a code that joins
/// someone's library or adds this Mac to one of the person's own.
struct MacWelcomeHome<RestoreCodes: View>: View {
    @CountsBody(MacWelcomeHome.self)
    private var countsBody

    /// A failed step the app ran for a library, shown as a callout under
    /// the tagline, titled by the step that failed, with Retry when it
    /// offers one.
    let loadError: LoadError?
    /// What launch found wrong, shown above `loadError` and never replaced by
    /// it.
    var launchProblems = LaunchProblems.none
    let canDeleteActiveLibrary: Bool
    let onOpenLibrary: (String) -> Void
    /// Finish the reset or restore of a library's copy on this Mac that
    /// stopped partway, with the one call that finishes it.
    let onFinishReplacement: (String, UnfinishedReplacement) -> Void
    /// Replace this Mac's copy of a library from the cloud: opens the reset
    /// for that library.
    let onOfferReset: (String, BridgeStoredAt) -> Void
    /// Run again the step that `loadError` says failed, which its notice
    /// offers when `LoadError.offersRetry` says so.
    let onRetry: (LoadError) -> Void
    /// The library whose unfinished join or restore on this Mac can't be
    /// read, listed as a row that offers to discard it.
    let unreadableInstallation: String?
    /// Delete that unfinished installation from this Mac, and list again.
    let onDiscardInstallation: (String) async -> Void
    /// Go to the step that asks the creator's name and creates a library.
    let onCreate: () -> Void
    /// What follows the libraries: the restore codes saved in iCloud
    /// Keychain, read from the listing, drawn disabled while a removal or a
    /// code's delete runs.
    let restoreCodes:
        (SavedRestoreCodes, SavedRestoreListing, _ disabled: Bool) ->
            RestoreCodes
    let onScanCode: () -> Void
    let onEnterCode: () -> Void
    /// Libraries on this Mac and the restore codes saved for others, which a
    /// `WelcomeListingsScope` keeps while another screen takes the first
    /// screen's place, so the first screen draws them as it comes back. Each
    /// appearance reads them again.
    let listings: WelcomeListings

    @Environment(LibrarySetup.self)
    private var setup
    @Environment(LibraryRemovals.self)
    private var removals

    /// The read of this device's libraries that the failed listing's Retry
    /// started, which a second tap and leaving the screen cancel.
    @State
    private var listingRetry = CancellableTaskSlot()
    /// The read of what a removal would lose and the question that follows
    /// it, which another Remove and leaving the screen cancel.
    @State
    private var removalQuestion = CancellableTaskSlot()
    /// The removal's confirmation and failure, which the flow waits on.
    @State
    private var asker = AlertAsker()

    private var discoveredLibraries: [BridgeLibrary] {
        listings.localLibraries.value?.libraries ?? []
    }

    /// Whether the listing has answered that this Mac has a library.
    private var hasLibraries: Bool {
        listings.localLibraries.value?.hasLibraries == true
    }

    /// The buttons stand on their own when the listing read no libraries or
    /// failed; once it lists some they are the items of the list's Add
    /// library…, and nothing shows while it loads.
    private var showsFirstRunActions: Bool {
        switch listings.localLibraries {
        case .loading: false
        case .failed: true
        case .loaded(let listed):
            !listed.hasLibraries && unreadableInstallation == nil
        }
    }

    /// Why reading the libraries failed, where no notice above says it: a
    /// launch whose read failed says why under the tagline, so the list says
    /// it no second time.
    private var unstatedListingFailure: DisplayError? {
        if loadError?.step == .libraryList { return nil }
        return listings.localLibraries.failure
    }

    /// Whether the libraries, or the restore codes under them, or the notice
    /// of a failed read of either, show: they are one column, a related gap
    /// apart.
    private var showsListings: Bool {
        unstatedListingFailure != nil || hasLibraries
            || unreadableInstallation != nil
            || listings.savedCodes.list.failure != nil
            || listings.savedCodes.list.value?.hasEntries == true
    }

    private var isBusy: Bool {
        removals.removing != nil || removals.isRetrying
    }

    var body: some View {
        // Scrolls only when the content outgrows the window; the room as
        // tall as the scroll view keeps it centered otherwise. The scroll
        // view's own layout gives that height, so a resize runs no body.
        ScrollView {
            ZStack {
                Color.clear.containerRelativeFrame(.vertical)
                content
                    .frame(maxWidth: .infinity)
            }
        }
        .scrollBounceBehavior(.basedOnSize)
        .readTaskUntilComplete { await listings.load(from: setup) }
        .onDisappear {
            listingRetry.cancel()
            removalQuestion.cancel()
        }
        .presentsAlerts(of: asker)
        .countsLayout(countsBody)
    }

    /// The failed open that shows under its library's row, once the list holds
    /// that library; any other failure shows under the tagline.
    private var openFailureInList: LoadError? {
        guard
            let loadError,
            case .libraryOpen(let libraryId, _) = loadError.step,
            discoveredLibraries.contains(where: { $0.id == libraryId })
        else { return nil }
        return loadError
    }

    private var content: some View {
        VStack(spacing: WelcomeLayout.belowLogo) {
            VStack(
                spacing: showsFirstRunActions
                    ? ThemeSpace.group : ThemeSpace.related + ThemeSpace.line
            ) {
                Logo(
                    size: showsFirstRunActions ? 120 : 72,
                    bob: true,
                    glow: true
                )
                Text("Your music, everywhere")
                    .themeText(.heading)
                    .fontWeight(.regular)
                    .foregroundStyle(Theme.textSecondary)
            }
            LaunchProblemNotices(launchProblems)
                .frame(maxWidth: WelcomeLayout.columnWidth)
            if let loadError, openFailureInList == nil {
                MacNotice(
                    title: loadError.step.title,
                    advice: loadError.noticeLine,
                    error: loadError.error,
                    action: loadError.noticeAction(onRetry)
                )
                .frame(maxWidth: WelcomeLayout.columnWidth)
            }
            if let unfinishedError = removals.unfinishedError {
                UnfinishedRemovalNotice(
                    error: unfinishedError,
                    canRetry: removals.unfinished?.canRetry == true,
                    isBusy: removals.isBusy,
                    finishing: removals.finishing,
                    removals: removals
                )
            }
            if showsListings {
                VStack(spacing: ThemeSpace.related) {
                    if let failure = unstatedListingFailure {
                        MacNotice(
                            title: String(
                                localized:
                                    "Could not list the libraries on this Mac"
                            ),
                            advice: nil,
                            error: failure,
                            action: failure.retryAction(perform: retryListing)
                        )
                        .frame(maxWidth: WelcomeLayout.columnWidth)
                    }
                    else if hasLibraries || unreadableInstallation != nil {
                        MacWelcomeLibraryList(
                            libraries: discoveredLibraries,
                            disabled: isBusy,
                            canDeleteActiveLibrary: canDeleteActiveLibrary,
                            progress: removals.progress(for:),
                            openFailure: openFailureInList,
                            unreadableInstallation: unreadableInstallation,
                            onDiscardInstallation: { discard($0) },
                            onOfferReset: { onOfferReset($0.id, $1) },
                            onOpen: { onOpenLibrary($0.id) },
                            onFinish: { onFinishReplacement($0.id, $1) },
                            onFinishRemoving: { finishRemoving($0) },
                            onRemove: { startRemoving($0) },
                            readStanding: setup.libraryStanding,
                            onCreate: onCreate,
                            onScanCode: onScanCode,
                            onEnterCode: onEnterCode
                        )
                    }
                    SavedCodesColumn(
                        codes: listings.savedCodes,
                        disabled: isBusy,
                        restoreCodes: restoreCodes
                    )
                }
                // The boards draw the libraries 2 pt lower under the tagline
                // than the 40 pt gap does: the tagline's text box is 19 pt
                // in the app and 18 pt on the boards.
                .padding(.top, ThemeSpace.line)
            }
            if showsFirstRunActions {
                MacWelcomeActions(
                    disabled: isBusy,
                    onCreate: onCreate,
                    onScanCode: onScanCode,
                    onEnterCode: onEnterCode
                )
            }
        }
        .padding(.horizontal)
        .padding(.top, showsFirstRunActions ? 0 : topPadding)
        .padding(
            .bottom,
            ThemeSpace.page
                + (showsFirstRunActions ? ThemeSpace.inline : ThemeSpace.edge)
        )
    }

    /// The boards pad the list's screen 24 + 4 points above and 32 + 16
    /// below, so its content sits 10 points above the window's middle.
    private var topPadding: CGFloat {
        ThemeSpace.section + ThemeSpace.inline
    }
}

extension MacWelcomeHome {
    /// Read this device's libraries again after a failed read, in place of a
    /// read an earlier tap started.
    private func retryListing() {
        listingRetry.replace(counting: setup.unanswered) {
            await listings.loadLocalLibraries(from: setup)
        }
    }

    /// Read what removing `library` would lose and ask about it, in place of
    /// the question an earlier Remove still reads for.
    private func startRemoving(_ library: BridgeLibrary) {
        removalQuestion.replace(task: {
            removals.count(closedLibrary: library) { loss in
                await askToRemove(library, losing: loss)
            }
        })
    }

    /// Ask about removing `library`, losing `loss`, and remove it. No `loss`
    /// means its count failed, which is offered back as an alert.
    private func askToRemove(
        _ library: BridgeLibrary,
        losing loss: RemovalLoss?
    ) async {
        guard let loss else { return await offerRetry() }
        guard
            await asker.ask(
                LibraryRemovalAlerts.confirmation(for: library, losing: loss)
            ) == 0
        else { return }
        remove(library, losing: loss)
    }

    /// Remove `library`, losing `loss`, which the person agreed to, so nothing
    /// cancels the removal.
    private func remove(
        _ library: BridgeLibrary,
        losing loss: RemovalLoss
    ) {
        // The command counts from the person's answer.
        UnansweredCommand.task(counting: setup.unanswered) {
            await listings.remove(
                closedLibrary: library,
                losing: loss,
                with: removals,
                from: setup,
                ended: offerRetryApart
            )
        }
    }

    /// Finish removing `library`, whose removal stopped partway.
    private func finishRemoving(_ library: BridgeLibrary) {
        // Dropped at the press: the command starts the removal in a later
        // turn, and a count that ends before then would ask.
        removals.dropCount()
        UnansweredCommand.task(counting: setup.unanswered) {
            await listings.finishRemoving(
                library,
                with: removals,
                from: setup,
                ended: offerRetryApart
            )
        }
    }

    /// Offer a removal's failure back as the removal ends, not once the lists
    /// are read again: the rows are on again when it ends, and what a press on
    /// them starts would drop a failure not yet said, or ask about something
    /// else over it. The question is no part of the removal's command, which
    /// goes on to read the lists.
    private func offerRetryApart() {
        UnansweredCommand.apart {
            _ = Task { await offerRetry() }
        }
    }

    /// Ask whether to discard the unreadable unfinished join or restore of
    /// `libraryId`. A removal's question would come over this one, so its
    /// count is dropped, at the press: one that ended before the task ran
    /// would ask first.
    private func discard(_ libraryId: String) {
        removals.dropCount()
        Task { await askToDiscard(libraryId) }
    }

    /// Ask whether to discard the unreadable unfinished join or restore of
    /// `libraryId`, and discard it.
    private func askToDiscard(_ libraryId: String) async {
        guard
            await asker.ask(InstallationDiscardAlert.confirmation) == 0
        else { return }
        await UnansweredCommand.run(counting: setup.unanswered) {
            await onDiscardInstallation(libraryId)
        }
    }

    /// When a removal failed, say so, and on Retry run again what failed.
    private func offerRetry() async {
        guard let failed = removals.failed else { return }
        let retry = await asker.ask(LibraryRemovalAlerts.failure(failed))
        removals.dismissFailure()
        guard failed.error.offersRetry, retry == 0 else { return }
        switch failed.retry {
        case .ask:
            startRemoving(failed.library)
        case .remove(let loss):
            remove(failed.library, losing: loss)
        case .finish:
            finishRemoving(failed.library)
        }
    }
}

/// The choose screen's shared column width.
enum WelcomeLayout {
    static let columnWidth: CGFloat = 420
    /// The gap under the logo block, which the boards draw as 40pt.
    static let belowLogo = ThemeSpace.page + ThemeSpace.related
}

/// What follows the libraries: the restore codes saved in iCloud Keychain,
/// or why they could not be read or one could not be deleted. A view of its
/// own, so that the codes' read answers this view and not the screen, whose
/// library rows show none of them. This view reads both the listing and
/// whether a delete runs: deleting the last code changes both at once, and the
/// leaving codes, which read neither, don't run again over the old listing.
private struct SavedCodesColumn<RestoreCodes: View>: View {
    @CountsBody(SavedCodesColumn.self)
    private var countsBody

    let codes: SavedRestoreCodes
    let disabled: Bool
    let restoreCodes:
        (SavedRestoreCodes, SavedRestoreListing, _ disabled: Bool) ->
            RestoreCodes

    var body: some View {
        Group {
            if let failure = codes.list.failure {
                MacNotice(
                    title: String(
                        localized:
                            "Could not read restore codes from your keychain"
                    ),
                    advice: nil,
                    error: failure
                )
                .frame(maxWidth: WelcomeLayout.columnWidth)
            }
            else if let listing = codes.list.value, listing.hasEntries {
                if let deleteError = codes.deleteError {
                    MacNotice(
                        title: String(
                            localized: "Could not delete the restore code"
                        ),
                        advice: nil,
                        error: deleteError
                    )
                    .frame(maxWidth: WelcomeLayout.columnWidth)
                }
                restoreCodes(
                    codes,
                    listing,
                    disabled || codes.deletingLibraryId != nil
                )
            }
        }
        .countsLayout(countsBody)
    }
}

/// Why a removal left this Mac's files for a library it already left, or why
/// reading or finishing that failed, with Retry while there is something to
/// finish and core reports that a second attempt can fix the failure. This
/// Mac already removed the library from its storage, so the notice does not
/// offer Reset from cloud….
private struct UnfinishedRemovalNotice: View {
    @CountsBody(UnfinishedRemovalNotice.self)
    private var countsBody

    let error: DisplayError
    let canRetry: Bool
    /// A count, a removal or a finishing runs, which lets no finishing
    /// start.
    let isBusy: Bool
    /// The steps of the finishing that Retry started, while it runs. The
    /// screen reads them: a read here would run this body again as the notice
    /// leaves.
    let finishing: LibrarySetupSteps?
    let removals: LibraryRemovals

    var body: some View {
        VStack(alignment: .leading, spacing: ThemeSpace.related) {
            MacNotice(
                title: String(localized: "Could not remove the library"),
                advice: nil,
                error: error,
                action: canRetry
                    ? ErrorAction(isDisabled: isBusy) {
                        removals.retryUnfinished()
                    }
                    : nil
            )
            if let finishing {
                MacProgressContainer(steps: finishing.steps) {
                    EmptyView()
                }
            }
        }
        .frame(maxWidth: WelcomeLayout.columnWidth, alignment: .leading)
        .countsLayout(countsBody)
    }
}
