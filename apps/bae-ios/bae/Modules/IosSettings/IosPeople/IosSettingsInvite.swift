import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import IosComponents
import IosServices
import SwiftUI
import os.log

private let logger = Logger.bae("IosSettingsInvite")

/// Invite a person: the access they reach the library's storage with (the
/// email of their account, or on S3 a key made for them or this device's own),
/// the role they join in and how long the invite lasts. The person types
/// their own name when they join. Create invite stays off until the access
/// is whole, and Cancel is off while the invite is being made. The sheet
/// opens the new invite through `onCreated`, and a failure keeps the form
/// with its notice. The creation runs on after the sheet closes: the invite
/// then waits in the list, and an alert shows why a creation failed.
struct IosSettingsInvite: View {
    @CountsBody(IosSettingsInvite.self)
    private var countsBody

    let onCreated: (String) -> Void

    @Environment(Sync.self)
    private var sync
    @Environment(ConfigStore.self)
    private var configStore
    @Environment(BugReports.self)
    private var bugReports
    @Environment(SessionMessages.self)
    private var messages
    @Environment(\.dismiss)
    private var dismiss

    @Environment(\.commandCount)
    private var commandCount
    @State
    private var email = ""
    @State
    private var keyId = ""
    @State
    private var secret = ""
    @State
    private var usesOwnKey = false
    @State
    private var role = BridgeMemberRole.member
    @State
    private var lifetime = BridgeInviteLifetime.sevenDays
    @FocusState
    private var emailFocused: Bool
    @FocusState
    private var keyFocus: IosS3KeyField?
    @State
    private var isCreating = false
    @State
    private var dismissal = IosSheetDismissal()
    @State
    private var failure: DisplayError?
    /// The cause of the failure, while its Details show.
    @State
    private var details: DisplayError?

    init(onCreated: @escaping (String) -> Void) {
        self.onCreated = onCreated
    }

    #if DEBUG
    // periphery:ignore - called by baeShots
    /// The form holding the typed `email`, or on S3 the `keyId` and
    /// `secret`, or this device's own key.
    init(email: String, keyId: String, secret: String, usesOwnKey: Bool) {
        onCreated = { _ in }
        _email = State(initialValue: email)
        _keyId = State(initialValue: keyId)
        _secret = State(initialValue: secret)
        _usesOwnKey = State(initialValue: usesOwnKey)
    }
    #endif

    /// Where the library is stored; none only for a library with no
    /// storage, which a phone's never is.
    private var storage: InviteStorage? { configStore.storage.map(InviteStorage.init) }

    /// The access the fields hold, or none while they are incomplete.
    private var access: BridgeInviteAccess? {
        storage?.access(email: email, keyId: keyId, secret: secret, usesOwnKey: usesOwnKey)
    }

    var body: some View {
        IosSheet(
            Text("Invite a person"),
            end: .action(Text("Create invite"), off: access == nil || isCreating, run: create),
            cancelOff: isCreating
        ) {
            ScrollView {
                if let storage {
                    IosInviteFields(
                        storage: storage,
                        email: $email,
                        keyId: $keyId,
                        secret: $secret,
                        usesOwnKey: $usesOwnKey,
                        role: $role,
                        lifetime: $lifetime,
                        emailFocus: $emailFocused,
                        keyFocus: $keyFocus
                    )
                    .onAppear { focusFirstField(for: storage) }
                    .onChange(of: usesOwnKey) { _, usesOwnKey in
                        if !usesOwnKey { focusFirstField(for: storage) }
                    }
                }
                if let failure {
                    IosNotice(
                        Text(verbatim: failure.line),
                        tone: .danger,
                        look: .quiet,
                        secondary: IosNoticeButton(label: Text("Details")) {
                            details = failure
                        }
                    )
                    .padding(.horizontal, ThemeSpace.edge)
                    .padding(.bottom, ThemeSpace.section)
                }
            }
        }
        .presentationDetents([.large])
        .failureAlert($details)
        // A library with no storage is a bug: report it, and close the
        // sheet instead of showing it empty.
        .onChange(of: configStore.storage == nil, initial: true) { _, missing in
            guard missing else { return }
            let detail = "the open library has no storage to invite a person to"
            BugReports.reportAndTell(
                "invite a person",
                detail: detail,
                reporter: bugReports,
                messages: messages,
                logger: logger
            )
            dismiss()
        }
        .background { IosSheetDismissal.Anchor(dismissal: dismissal).allowsHitTesting(false) }
        .onDisappear { dismissal.finished(closed: true) }
        .countsLayout(countsBody)
    }

    private func focusFirstField(for storage: InviteStorage) {
        if storage == .s3 {
            keyFocus = usesOwnKey ? nil : .id
        }
        else {
            emailFocused = true
        }
    }

    private func create() {
        guard let access, !isCreating else { return }
        failure = nil
        isCreating = true
        let messages = messages
        UnansweredCommand.task(counting: commandCount) {
            defer { isCreating = false }
            do {
                let invite = try await sync.inviteMember(role, access, lifetime)
                if !(await dismissal.waitForOutcome()) { onCreated(invite) }
            }
            catch {
                logger.error("invite creation failed: \(String(reflecting: error))")
                guard let failed = DisplayError(error) else { return }
                if await dismissal.waitForOutcome() {
                    messages.show(failed.rewording { String(localized: "Could not invite: \($0)") })
                }
                else {
                    failure = failed
                }
            }
        }
    }
}
