// A modal wizard, so sync is either fully configured or not at all.

import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import Combine
import MacComponents
import MacServices
import SwiftUI

// MARK: - Wizard Steps

enum WizardStep: Equatable {
    case selectProvider
    case configure(BridgeCloudProvider)
    /// The storage is connected: the last screen shows the restore code.
    case restoreCode(BridgeCloudProvider, stored: BridgeStorageLocation)
}

// MARK: - MacSettingsSyncSetup

/// Sets up the library's storage: choose a provider and Continue, then its
/// short form or sign-in and folder choice, then the restore code, which is
/// where setup ends for every provider. Success records the location coven
/// connected.
public struct MacSettingsSyncSetup: View {
    @CountsBody(MacSettingsSyncSetup.self)
    private var countsBody

    /// Cancel on the list closes the sheet.
    let onCancel: () -> Void
    /// Done on the restore code ends setup.
    let onDone: () -> Void
    /// The places this build offers, in the bridge's display order. The list
    /// is never empty: every build offers S3.
    private let providers: [BridgeCloudProvider]

    #if BAE_OAUTH_PROVIDERS
        @Environment(CloudSyncSetup.self)
        private var cloudSyncSetup
    #endif
    @Environment(Sync.self)
    private var sync
    @Environment(\.commandCount)
    private var commandCount

    @State
    private var step: WizardStep = .selectProvider
    /// The restore code the last screen shows, made once setup is done.
    @State
    private var restoreCode = RestoreCodeReveal()
    /// The provider the list has selected, which Continue opens.
    @State
    private var choice: BridgeCloudProvider
    /// The setup a step runs; a cancelled one leaves the wizard on its step
    /// once its call ends.
    @State
    private var run = StorageSetupRun()
    /// Sends before each change of step, so the sheet fades from the step it
    /// showed to the next.
    @State
    private var stepChanges = PassthroughSubject<Void, Never>()

    public init(
        onCancel: @escaping () -> Void,
        onDone: @escaping () -> Void
    ) {
        let providers = availableCloudProviders()
        self.providers = providers
        self.onCancel = onCancel
        self.onDone = onDone
        _choice = State(initialValue: providers[0])
    }

    #if DEBUG
        private var staging: MacSettingsSyncSetupStaging?

        // periphery:ignore - called by baeShots
        /// The wizard on the screen `staging` names.
        public init(staging: MacSettingsSyncSetupStaging) {
            providers = staging.providers
            onCancel = {}
            onDone = {}
            self.staging = staging
            _choice = State(initialValue: staging.choice)
            _run = State(initialValue: staging.run)
            _step = State(initialValue: staging.step)
            _restoreCode = State(initialValue: staging.reveal)
        }
    #endif

    public var body: some View {
        MacSheet(verbatim: headerTitle, message: headerMessage, width: 460) {
            Group {
                switch step {
                case .selectProvider:
                    providerList
                case .configure(let provider):
                    configureStep(for: provider)
                case .restoreCode(_, let stored):
                    RestoreCodeStep(
                        onDone: onDone,
                        reveal: restoreCode,
                        stored: stored
                    )
                }
            }
        } footer: {
            EmptyView()
        }
        // Escape closes the setup until it shows the restore code, which only
        // Done leaves.
        .interactiveDismissDisabled(showsRestoreCode)
        .fitsParentWindow()
        .background {
            WindowCrossfade(
                changes: stepChanges.eraseToAnyPublisher(),
                duration: 0.15
            )
        }
        .environment(run)
        .countsLayout(countsBody)
    }

    private var showsRestoreCode: Bool {
        if case .restoreCode = step {
            true
        }
        else {
            false
        }
    }

    /// The line under the title, where the step has one.
    private var headerMessage: LocalizedStringKey? {
        switch step {
        case .selectProvider:
            "Choose where to keep this library. bae encrypts everything before it leaves this Mac."
        case .configure(.cloudKit):
            "This library’s cloud home will be bae’s space in iCloud, using the Apple Account this Mac is signed in to."
        case .configure(.ownComputer):
            "Your other devices can connect while this library is open in bae and this Mac is awake. The library’s shared copy will be on this Mac alone. If you lose this Mac, your other devices keep only what they already have."
        case .configure, .restoreCode:
            nil
        }
    }

    /// One screen back: from a provider's screen to the list of providers.
    private func leave() {
        show(.selectProvider)
    }

    /// Fades the sheet from the step it shows to `next`.
    private func show(_ next: WizardStep) {
        stepChanges.send()
        step = next
    }

    private var headerTitle: String {
        switch step {
        case .selectProvider:
            String(localized: "Set up sync")
        case .configure(let provider), .restoreCode(let provider, _):
            String(
                localized: "Set up sync: \(provider.setupName)",
                comment:
                    "Title of the sheet that sets up sync, once a provider is chosen; the argument is the provider's name"
            )
        }
    }

    // MARK: - Provider List

    private var providerList: some View {
        VStack(spacing: 0) {
            Form {
                MacSection {
                    MacRadioRows(
                        providers.map { provider in
                            .init(
                                provider,
                                .init(
                                    title: Text(provider.setupName),
                                    note: Text(provider.setupSummary),
                                    accessibilityLabel: [
                                        provider.setupName,
                                        provider.setupSummary,
                                    ]
                                    .joined(separator: " ")
                                )
                            )
                        },
                        selected: choice,
                        choose: { choice = $0 }
                    )
                }
            }
            .formStyle(.settingsBoxInSheet)
            .fitsItsContent()

            MacSheetFooter {
                MacButton("Cancel") { onCancel() }
                MacButton("Continue", kind: .primary) {
                    show(.configure(choice))
                }
                .keyboardShortcut(.defaultAction)
            }
        }
    }

    // MARK: - Configure Step

    /// A provider compiled out of this build can't be selected.
    @ViewBuilder
    private func configureStep(for provider: BridgeCloudProvider) -> some View {
        switch provider {
        case .s3:
            s3Form
        case .dropbox:
            #if BAE_OAUTH_PROVIDERS
                OAuthFolderSetup(
                    browser: folderBrowser(.dropbox),
                    leave: leave,
                    onConnected: connected
                )
            #else
                EmptyView()
            #endif
        case .oneDrive:
            #if BAE_OAUTH_PROVIDERS
                OAuthFolderSetup(
                    browser: folderBrowser(.oneDrive),
                    leave: leave,
                    onConnected: connected
                )
            #else
                EmptyView()
            #endif
        case .cloudKit:
            #if BAE_CLOUDKIT
                CloudKitSetup(leave: leave, onConnected: connected)
            #else
                EmptyView()
            #endif
        case .ownComputer:
            OwnComputerSetup(
                staged: stagedFailure,
                leave: leave,
                onConnected: connected
            )
        // No app offers bae cloud.
        case .storageService:
            EmptyView()
        }
    }

    #if BAE_OAUTH_PROVIDERS
        private func folderBrowser(
            _ provider: StorageFolderBrowser.Provider
        ) -> StorageFolderBrowser {
            #if DEBUG
                if case .folders(let browser)? = staging?.fields {
                    return browser
                }
            #endif
            return cloudSyncSetup.folderBrowser(
                provider,
                counting: commandCount
            )
        }
    #endif

    /// The failure that a shot has this Mac's setup open on.
    private var stagedFailure: DisplayError? {
        #if DEBUG
            if case .fieldless(let failure)? = staging?.fields {
                return failure
            }
        #endif
        return nil
    }

    private var s3Form: MacS3Form {
        #if DEBUG
            if case .s3(let form)? = staging?.fields {
                return form
            }
        #endif
        return MacS3Form(leave: leave, onConnected: connected)
    }

    /// The storage is connected: show the restore code before the sheet
    /// closes, whether or not the Mac's keychain carries it anywhere else.
    /// The code is made as its screen opens, so the screen first draws it
    /// being made.
    private func connected(_ stored: BridgeStorageLocation) {
        restoreCode.open(sync: sync, counting: commandCount)
        show(.restoreCode(choice, stored: stored))
    }
}

#if BAE_CLOUDKIT
    /// Uses the Apple Account this Mac is signed in to.
    private struct CloudKitSetup: View {
        @CountsBody(CloudKitSetup.self)
        private var countsBody

        let leave: () -> Void
        let onConnected: (BridgeStorageLocation) -> Void

        @Environment(CloudSyncSetup.self)
        private var cloudSyncSetup

        var body: some View {
            SetupStep(
                ready: true,
                operation: {
                    try await cloudSyncSetup.useCloudKit($0).location
                },
                leave: leave,
                onConnected: onConnected,
                fields: { EmptyView() }
            )
            .countsLayout(countsBody)
        }
    }
#endif

/// Makes this Mac the computer that keeps the library. The sheet's message
/// says what to know first, and the step asks for nothing.
private struct OwnComputerSetup: View {
    @CountsBody(OwnComputerSetup.self)
    private var countsBody

    /// The failure the step opens on, which a shot stages.
    let staged: DisplayError?
    let leave: () -> Void
    let onConnected: (BridgeStorageLocation) -> Void

    @Environment(LibraryKeeping.self)
    private var keeping

    var body: some View {
        step.countsLayout(countsBody)
    }

    private var step: some View {
        let step = SetupStep(
            ready: true,
            operation: { try await keeping.keepLibraryHere($0) },
            leave: leave,
            onConnected: onConnected,
            failureTitle: String(
                localized: "Could not create the shared copy",
                comment:
                    "Setting up sync on this Mac: the title of the notice over why the library's shared copy could not be made"
            ),
            describe: Self.reason,
            titled: { _ in
                String(
                    localized: "Creating the shared copy on this Mac…",
                    comment:
                        "Setting up sync on this Mac: the line over the progress bar while bae makes the library's shared copy"
                )
            },
            fields: { EmptyView() }
        )
        #if DEBUG
            return step.opening(on: staged)
        #else
            return step
        #endif
    }

    /// A full disk is this Mac's, which core's line doesn't say.
    private static func reason(_ error: any Error) -> DisplayError? {
        guard
            case BridgeError.Diagnostic(category: .diskFull, _, _) = error
        else { return nil }
        return DisplayError(error)?
            .rewording { _ in
                String(localized: "There is no space left on this Mac.")
            }
    }
}

/// Setup's last screen, for every provider: the library's restore code, which
/// gets the person back in if they lose every device. bae can't tell whether
/// the Mac's keychain carries it anywhere else, so setup ends here, and Done
/// lands on the Sync page; Settings holds the code too.
private struct RestoreCodeStep: View {
    @CountsBody(RestoreCodeStep.self)
    private var countsBody

    let onDone: () -> Void
    /// The code, which the wizard opens as this screen opens, or a shot
    /// stages.
    let reveal: RestoreCodeReveal
    /// Where setup stored the library, which the notes under the code and the
    /// printed page go by.
    let stored: BridgeStorageLocation

    var body: some View {
        VStack(spacing: 0) {
            Form {
                MacRestoreCode(
                    reveal: reveal,
                    location: stored,
                    onPrint: { code in
                        RestoreCodePrinting.print(code: code, location: stored)
                    },
                    header: { Text("Restore code") }
                )
            }
            .formStyle(.settingsInSheet())
            .fitsItsContent()

            MacSheetFooter {
                MacButton("Done", kind: .primary) { onDone() }
                    .keyboardShortcut(.defaultAction)
            }
        }
        .onDisappear { reveal.close() }
        .countsLayout(countsBody)
    }
}

extension SetupStep where Leading == EmptyView {
    init(
        ready: Bool,
        operation:
            @escaping (BridgeStorageSetupRun) async throws ->
            BridgeStorageLocation,
        leave: @escaping () -> Void,
        onConnected: @escaping (BridgeStorageLocation) -> Void,
        claim: @escaping (any Error) -> Bool = { _ in false },
        failureTitle: String? = nil,
        describe: @escaping (any Error) -> DisplayError? = { _ in nil },
        titled: @escaping (BridgeStorageSetupProgress) -> String = {
            $0.title
        },
        @ViewBuilder fields: () -> Fields
    ) {
        self.init(
            ready: ready,
            operation: operation,
            leave: leave,
            onConnected: onConnected,
            claim: claim,
            failureTitle: failureTitle,
            describe: describe,
            titled: titled,
            leading: { EmptyView() },
            fields: fields
        )
    }
}

/// A setup step's fields above its footer: Cancel, which goes back one screen
/// and, while the connection is set up, stops it, and the one action. A
/// failure shows at the top of the form, over the fields. While the
/// connection is set up, the step it runs shows over its bar in place of the
/// fields, with only Cancel under it, and a cancel under way shows there in
/// its place.
struct SetupStep<Fields: View, Leading: View>: View {
    @CountsBody(SetupStep.self)
    private var countsBody

    let ready: Bool
    /// Set the storage up, writing each step into the setup's stream.
    let operation: (BridgeStorageSetupRun) async throws -> BridgeStorageLocation
    /// Go back one screen, when no setup runs.
    let leave: () -> Void
    let onConnected: (BridgeStorageLocation) -> Void
    /// Offered a failed setup before the step shows it at the top: true when
    /// the fields show it instead.
    let claim: (any Error) -> Bool
    /// The title over a failed setup's words; nil shows the words alone.
    let failureTitle: String?
    /// The words a failed setup shows at the top, for the failures the step
    /// words itself; nil leaves core's.
    let describe: (any Error) -> DisplayError?
    /// The words for a step of the running setup.
    let titled: (BridgeStorageSetupProgress) -> String
    /// What sits at the left of the footer, opposite the actions.
    let leading: Leading
    let fields: Fields

    init(
        ready: Bool,
        operation:
            @escaping (BridgeStorageSetupRun) async throws ->
            BridgeStorageLocation,
        leave: @escaping () -> Void,
        onConnected: @escaping (BridgeStorageLocation) -> Void,
        claim: @escaping (any Error) -> Bool = { _ in false },
        failureTitle: String? = nil,
        describe: @escaping (any Error) -> DisplayError? = { _ in nil },
        titled: @escaping (BridgeStorageSetupProgress) -> String = {
            $0.title
        },
        @ViewBuilder leading: () -> Leading,
        @ViewBuilder fields: () -> Fields
    ) {
        self.ready = ready
        self.operation = operation
        self.leave = leave
        self.onConnected = onConnected
        self.claim = claim
        self.failureTitle = failureTitle
        self.describe = describe
        self.titled = titled
        self.leading = leading()
        self.fields = fields()
    }

    @Environment(Sync.self)
    private var sync
    @Environment(StorageSetupRun.self)
    private var run
    @Environment(\.commandCount)
    private var commandCount
    @State
    private var error: DisplayError?

    #if DEBUG
        /// This step opening on `failure`, which a shot stages.
        func opening(on failure: DisplayError?) -> Self {
            var step = self
            step._error = State(initialValue: failure)
            return step
        }
    #endif

    var body: some View {
        let cancel = cancel
        return VStack(spacing: 0) {
            if run.isRunning {
                StorageSetupRunLine(run: run, titled: titled)
                    .padding(
                        .bottom,
                        cancel == nil ? 0 : ThemeSpace.related + ThemeSpace.line
                    )
                    .frame(maxWidth: .infinity, alignment: .leading)
            }
            else {
                if let error {
                    // A sheet's notice is a quiet row, as the design system
                    // draws one inside a dialog.
                    notice(error)
                        .padding(.bottom, ThemeSpace.related + ThemeSpace.line)
                }
                fields
            }
            if cancel != nil || !run.isRunning {
                MacSheetFooter(
                    lead: { if !run.isRunning { leading } },
                    trailing: {
                        if let cancel {
                            MacButton("Cancel") { cancel() }
                                .disabled(run.isCancelling)
                        }
                        if !run.isRunning {
                            MacButton("Set up", kind: .primary) {
                                connect()
                            }
                            .keyboardShortcut(.defaultAction)
                            .disabled(!ready)
                        }
                    }
                )
            }
        }
        .onDisappear { run.leave() }
        .countsLayout(countsBody)
    }

    private func notice(_ error: DisplayError) -> MacNotice {
        if let failureTitle {
            MacNotice(
                title: failureTitle,
                advice: error.line,
                error: error,
                look: .quiet
            )
        }
        else {
            MacNotice(error: error, look: .quiet)
        }
    }

    /// What Cancel does: stop the setup that runs, or go back. Nothing while
    /// the setup is past its point of no return.
    private var cancel: (() -> Void)? {
        if !run.isRunning { return leave }
        guard run.cancelOffered || run.isCancelling else { return nil }
        return { run.cancel(sync) }
    }

    private func connect() {
        error = nil
        run.start(
            sync.followStorageSetup(),
            counting: commandCount,
            operation: operation,
            onConnected: onConnected,
            onFailed: { failure in
                if !claim(failure) {
                    error = describe(failure) ?? DisplayError(failure)
                }
            }
        )
    }
}

#if DEBUG
    /// What a shot stages in `MacSettingsSyncSetup` in place of the person's steps.
    @MainActor
    public struct MacSettingsSyncSetupStaging {
        /// What a provider's own screen holds.
        enum Provider {
            /// Dropbox or OneDrive's sign-in or folder choice, as it stands.
            case folders(StorageFolderBrowser)
            /// S3's form, as it stands.
            case s3(MacS3Form)
            /// iCloud's or this Mac's, which has no fields; this Mac's opens
            /// on `failure`.
            case fieldless(failure: DisplayError?)
        }

        /// The screen the wizard opens on, with what it holds.
        enum Screen {
            /// The list of providers, with one selected.
            case providers(chosen: BridgeCloudProvider)
            /// A provider's own screen.
            case provider(BridgeCloudProvider, Provider)
            /// The restore code's screen.
            case restoreCode(
                BridgeCloudProvider,
                stored: BridgeStorageLocation,
                RestoreCodeReveal
            )
        }

        let screen: Screen
        /// The places the list offers.
        var providers = availableCloudProviders()

        /// The wizard's step for `screen`.
        var step: WizardStep {
            switch screen {
            case .providers: .selectProvider
            case .provider(let provider, _): .configure(provider)
            case .restoreCode(let provider, let stored, _):
                .restoreCode(provider, stored: stored)
            }
        }

        /// The provider the list has selected.
        var choice: BridgeCloudProvider {
            switch screen {
            case .providers(let chosen): chosen
            case .provider(let provider, _), .restoreCode(let provider, _, _):
                provider
            }
        }

        /// The provider's own screen, when `screen` is that.
        var fields: Provider? {
            if case .provider(_, let fields) = screen {
                fields
            }
            else {
                nil
            }
        }

        /// The restore code, when `screen` is its screen.
        var reveal: RestoreCodeReveal {
            if case .restoreCode(_, _, let reveal) = screen {
                reveal
            }
            else {
                RestoreCodeReveal()
            }
        }
        var run = StorageSetupRun()
    }
#endif

extension View {
    /// Draws a scrollable view at the height of its rows, so the sheet around
    /// it is as tall as its step needs and its buttons sit right under the
    /// rows they act on. When the rows are taller than the room the sheet
    /// has, the form scrolls and the buttons stay under it.
    func fitsItsContent() -> some View {
        ViewThatFits(in: .vertical) {
            scrollDisabled(true).fixedSize(horizontal: false, vertical: true)
            self
        }
    }
}
