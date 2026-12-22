import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import MacComponents
import SwiftUI
import os.log

private let logger = Logger.bae("InvitePersonSheet")

/// An admin invites a person: the account they share the library with, or on
/// S3 a key made for them or this device's own, the role they join in and how
/// long the invite lasts. The invited person types their own name when they
/// join. `onCreated` receives the new invite's id, for People to show its
/// code.
public struct InvitePersonSheet: View {
    @CountsBody(InvitePersonSheet.self)
    private var countsBody

    let onCreated: (String) -> Void
    let onDismiss: () -> Void

    public init(
        onCreated: @escaping (String) -> Void,
        onDismiss: @escaping () -> Void
    ) {
        self.onCreated = onCreated
        self.onDismiss = onDismiss
    }

    @Environment(Sync.self)
    private var sync
    @Environment(ConfigStore.self)
    private var configStore
    @Environment(\.commandCount)
    private var commandCount

    @State
    private var email = ""
    @State
    private var accessKeyId = ""
    @State
    private var secretAccessKey = ""
    @State
    private var usesOwnKey = false
    @State
    private var role = BridgeMemberRole.member
    @State
    private var lifetime = BridgeInviteLifetime.sevenDays
    @State
    private var task: Task<Void, Never>?
    @State
    private var error: DisplayError?

    /// Where the library is stored; none until it is set up, which an invite
    /// needs.
    private var storage: InviteStorage? {
        configStore.storage.map(InviteStorage.init)
    }

    private var access: BridgeInviteAccess? {
        storage?
            .access(
                email: email,
                keyId: accessKeyId,
                secret: secretAccessKey,
                usesOwnKey: usesOwnKey
            )
    }

    public var body: some View {
        Group {
            if let storage {
                InvitePersonSheetContent(
                    storage: storage,
                    email: $email,
                    accessKeyId: $accessKeyId,
                    secretAccessKey: $secretAccessKey,
                    usesOwnKey: $usesOwnKey,
                    role: $role,
                    lifetime: $lifetime,
                    error: error,
                    canCreate: access != nil && task == nil,
                    onCreate: create,
                    onCancel: onDismiss
                )
            }
        }
        .onDisappear { task?.cancel() }
        .countsLayout(countsBody)
    }

    private func create() {
        guard let access else { return }
        error = nil
        task = UnansweredCommand.task(counting: commandCount) {
            defer { task = nil }
            do {
                onCreated(try await sync.inviteMember(role, access, lifetime))
            }
            catch is CancellationError {
                logger.debug("invite creation cancelled")
            }
            catch {
                logger.error(
                    "invite creation failed: \(String(reflecting: error))"
                )
                self.error = DisplayError(error)
            }
        }
    }
}

/// The Invite a person sheet: the invite's fields, and in its footer Create
/// invite and, on S3, the button that switches between a key made for the
/// invited person and this device's own.
struct InvitePersonSheetContent: View {
    @CountsBody(InvitePersonSheetContent.self)
    private var countsBody

    let storage: InviteStorage
    @Binding
    var email: String
    @Binding
    var accessKeyId: String
    @Binding
    var secretAccessKey: String
    @Binding
    var usesOwnKey: Bool
    @Binding
    var role: BridgeMemberRole
    @Binding
    var lifetime: BridgeInviteLifetime
    let error: DisplayError?
    let canCreate: Bool
    let onCreate: () -> Void
    let onCancel: () -> Void

    var body: some View {
        MacSheet("Invite a person", width: 440) {
            MacInviteFields(
                storage: storage,
                email: $email,
                accessKeyId: $accessKeyId,
                secretAccessKey: $secretAccessKey,
                usesOwnKey: $usesOwnKey,
                role: $role,
                lifetime: $lifetime,
                error: error
            )
        } footer: {
            MacSheetFooter(
                lead: {
                    if storage == .s3 {
                        if usesOwnKey {
                            MacButton("Use their own key instead") {
                                usesOwnKey = false
                            }
                        }
                        else {
                            MacButton("Use my key instead") {
                                usesOwnKey = true
                            }
                        }
                    }
                },
                trailing: {
                    MacButton("Cancel", action: onCancel)
                        .keyboardShortcut(.cancelAction)
                    MacButton("Create invite", kind: .primary, action: onCreate)
                        .keyboardShortcut(.defaultAction)
                        .disabled(!canCreate)
                }
            )
        }
        .countsLayout(countsBody)
    }
}
