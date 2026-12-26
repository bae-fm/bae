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

    /// Cancel on the list, or on the one provider's screen of a build with
    /// no list, closes the sheet.
    let onCancel: () -> Void
    /// Done on the restore code ends setup.
    let onDone: () -> Void
    /// The providers the sheet offers, in the bridge's display order.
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

    /// The sheet over `providers`, which is this build's unless a test
    /// gives its own. The list is never empty: every build offers S3.
    public init(
        providers: [BridgeCloudProvider] = availableCloudProviders(),
        onCancel: @escaping () -> Void,
        onDone: @escaping () -> Void
    ) {
        self.providers = providers
        self.onCancel = onCancel
        self.onDone = onDone
        _choice = State(initialValue: providers[0])
        if providers.count == 1 {
            _step = State(initialValue: .configure(providers[0]))
        }
    }

    #if DEBUG
        private var staging: MacSettingsSyncSetupStaging?

        // periphery:ignore - called by baeShots
        /// The wizard on the screen `staging` names.
        public init(staging: MacSettingsSyncSetupStaging) {
            providers = availableCloudProviders()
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
        .modifier(FitsParentWindow())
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
            "Choose where this library is kept. Everything is encrypted on this Mac before it is uploaded."
        case .configure(.cloudKit):
            "This library’s cloud home will be bae’s space in iCloud, using the Apple Account this Mac is signed in to."
        case .configure, .restoreCode:
            nil
        }
    }

    /// One screen back: from a provider's screen to the list of providers, or
    /// out of the sheet when the build offers one provider and has no list.
    private func leave() {
        guard providers.count > 1 else {
            onCancel()
            return
        }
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
            String(localized: "Set up a cloud home")
        case .configure(let provider), .restoreCode(let provider, _):
            String(
                localized: "Set up a cloud home: \(provider.displayName)",
                comment:
                    "Cloud home setup sheet title once a provider is chosen; the argument is the provider's name"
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
                                    title: Text(provider.displayName),
                                    note: Text(provider.setupSummary),
                                    accessibilityLabel:
                                        "\(provider.displayName) \(provider.setupSummary)"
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
    private func connected(_ setup: BridgeStorageSetup) {
        restoreCode.open(sync: sync, counting: commandCount)
        show(.restoreCode(choice, stored: setup.location))
    }
}

#if BAE_CLOUDKIT
    /// Uses the Apple Account this Mac is signed in to.
    private struct CloudKitSetup: View {
        @CountsBody(CloudKitSetup.self)
        private var countsBody

        let leave: () -> Void
        let onConnected: (BridgeStorageSetup) -> Void

        @Environment(CloudSyncSetup.self)
        private var cloudSyncSetup

        var body: some View {
            SetupStep(
                ready: true,
                operation: { try await cloudSyncSetup.useCloudKit($0) },
                leave: leave,
                onConnected: onConnected,
                fields: { EmptyView() }
            )
            .countsLayout(countsBody)
        }
    }
#endif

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
    /// Where setup stored the library, which the printed page names.
    let stored: BridgeStorageLocation

    var body: some View {
        VStack(spacing: 0) {
            Form {
                MacRestoreCode(
                    reveal: reveal,
                    onPrint: { code in
                        RestoreCodePrinting.print(
                            code: code,
                            location: stored.accountLine
                        )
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
            @escaping (BridgeStorageSetupRun) async throws -> BridgeStorageSetup,
        leave: @escaping () -> Void,
        onConnected: @escaping (BridgeStorageSetup) -> Void,
        claim: @escaping (any Error) -> Bool = { _ in false },
        describe: @escaping (any Error) -> DisplayError? = { _ in nil },
        checkedFolder: String? = nil,
        @ViewBuilder fields: () -> Fields
    ) {
        self.init(
            ready: ready,
            operation: operation,
            leave: leave,
            onConnected: onConnected,
            claim: claim,
            describe: describe,
            checkedFolder: checkedFolder,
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
    let operation: (BridgeStorageSetupRun) async throws -> BridgeStorageSetup
    /// Go back one screen, when no setup runs.
    let leave: () -> Void
    let onConnected: (BridgeStorageSetup) -> Void
    /// Offered a failed setup before the step shows it at the top: true when
    /// the fields show it instead.
    let claim: (any Error) -> Bool
    /// The words a failed setup shows at the top, for the failures the step
    /// words itself; nil leaves core's.
    let describe: (any Error) -> DisplayError?
    /// The name of the folder the person chose, which the setup's check of it
    /// speaks of; nil when none was chosen.
    let checkedFolder: String?
    /// What sits at the left of the footer, opposite the actions.
    let leading: Leading
    let fields: Fields

    init(
        ready: Bool,
        operation:
            @escaping (BridgeStorageSetupRun) async throws -> BridgeStorageSetup,
        leave: @escaping () -> Void,
        onConnected: @escaping (BridgeStorageSetup) -> Void,
        claim: @escaping (any Error) -> Bool = { _ in false },
        describe: @escaping (any Error) -> DisplayError? = { _ in nil },
        checkedFolder: String? = nil,
        @ViewBuilder leading: () -> Leading,
        @ViewBuilder fields: () -> Fields
    ) {
        self.ready = ready
        self.operation = operation
        self.leave = leave
        self.onConnected = onConnected
        self.claim = claim
        self.describe = describe
        self.checkedFolder = checkedFolder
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
        // periphery:ignore - called by MacS3Form's staged form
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
                StorageSetupRunLine(run: run, checkedFolder: checkedFolder)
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
                    MacNotice(error: error, look: .quiet)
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
            // periphery:ignore - staged by baeShots
            /// iCloud's, which has no fields.
            case iCloud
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

/// How far below the top of its window a sheet hangs.
private let sheetHang: CGFloat = 36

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

/// Keeps a sheet no taller than its window's height less where the sheet
/// hangs, so a taller step scrolls its form. Nothing limits the sheet before
/// AppKit has attached it to a window. The window's height is read here, so a
/// change to it runs no body of the sheet's content. macOS 27 itself keeps a
/// sheet 36 points inside its window at the top and at the bottom, a tighter
/// limit than this one; nobody has checked macOS 15, which bae also runs on.
private struct FitsParentWindow: ViewModifier {
    @State
    private var parentHeight: CGFloat?

    func body(content: Content) -> some View {
        content
            .frame(maxHeight: parentHeight.map { $0 - sheetHang })
            .background(ParentWindowHeight(height: $parentHeight))
    }
}

/// Tells its owner the height of the window at the bottom of the sheets the
/// sheet hangs from, once AppKit shows the sheet and each time that window
/// resizes. The watch ends when the view leaves its window and when the view
/// is freed.
private struct ParentWindowHeight: NSViewRepresentable {
    @Binding
    var height: CGFloat?

    func makeNSView(context: Context) -> HostView {
        let view = HostView()
        view.report = { height = $0 }
        return view
    }

    func updateNSView(_ view: HostView, context: Context) {
        view.report = { height = $0 }
    }

    final class HostView: NSView {
        var report: (CGFloat) -> Void = { _ in }
        private var rootWatch: SheetRootWatch?

        override func viewDidMoveToWindow() {
            super.viewDidMoveToWindow()
            rootWatch = nil
            guard let window else { return }
            rootWatch = SheetRootWatch(of: window) { [weak self] root in
                self?.report(root.frame.height)
            }
        }
    }
}
