import BaeKit
import SwiftUI
import os.log

private let logger = Logger.bae("InvitePersonSheet")

/// Invite a person: the access they reach the library's storage with (the
/// email of their account, or on S3 a key made for them or this device's own),
/// the role they join in and how long the invite lasts. The person types
/// their own name when they join. Create invite stays off until the access
/// is whole; it opens the new invite through `onCreated`, and a failure
/// keeps the form with its notice.
struct InvitePersonSheet: View {
    let onCreated: (String) -> Void

    @Environment(Sync.self)
    private var sync
    @Environment(ConfigStore.self)
    private var configStore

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
    @State
    private var creating: Task<Void, Never>?
    @State
    private var failure: DisplayError?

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

    /// Where the library is stored; none until it is set up, which an invite
    /// needs.
    private var storage: IosInviteStorage? {
        switch configStore.storage {
        case .dropbox: .dropbox
        case .oneDrive: .oneDrive
        case .cloudKit: .iCloud
        case .s3: .s3
        case nil: nil
        }
    }

    /// The access the fields hold, or none while they are incomplete.
    private var access: BridgeInviteAccess? {
        switch storage {
        case nil:
            return nil
        case .s3:
            if usesOwnKey { return .heldS3AccessKey }
            if keyId.isEmpty || secret.isEmpty { return nil }
            return .s3AccessKey(accessKeyId: keyId, secretAccessKey: secret)
        case .dropbox, .oneDrive, .iCloud:
            let trimmed = email.trimmingCharacters(in: .whitespaces)
            return trimmed.isEmpty ? nil : .providerAccount(email: trimmed)
        }
    }

    var body: some View {
        IosSheet(
            Text("Invite a person"),
            end: .action(Text("Create invite"), off: access == nil || creating != nil, run: create)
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
                        lifetime: $lifetime
                    )
                }
                if let failure {
                    IosNotice(
                        Text(verbatim: failure.line),
                        subtitle: failure.detail.map { Text(verbatim: $0) },
                        tone: .danger,
                        look: .quiet
                    )
                    .padding(.horizontal, ThemeSpace.edge)
                    .padding(.bottom, ThemeSpace.section)
                }
            }
        }
        .presentationDetents([.large])
        .onDisappear { creating?.cancel() }
    }

    private func create() {
        guard let access else { return }
        failure = nil
        creating = Task {
            defer { creating = nil }
            do {
                onCreated(try await sync.invitePerson(role, access, lifetime))
            }
            catch {
                logger.error("invite creation failed: \(String(reflecting: error))")
                // A creation cancelled with its sheet shows nothing.
                failure = DisplayError(error)
            }
        }
    }
}
