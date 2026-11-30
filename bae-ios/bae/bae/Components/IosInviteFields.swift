import BaeKit
import SwiftUI

/// What the invited person reaches the library's storage with: the account
/// they sign in to, named for the provider, or on S3 a key.
enum IosInviteStorage: Equatable {
    case dropbox
    case oneDrive
    case iCloud
    case s3
}

/// The invite form: the email of the person's account at the storage, or on
/// S3 a key made for them with the action row that switches to this device's
/// own key (`usesOwnKey`) and back; then the role and how long the invite
/// lasts, each a segmented control in a row. The first field takes the
/// caret as the form opens.
struct IosInviteFields: View {
    private let storage: IosInviteStorage
    @Binding
    private var email: String
    @Binding
    private var keyId: String
    @Binding
    private var secret: String
    @Binding
    private var usesOwnKey: Bool
    @Binding
    private var role: BridgeMemberRole
    @Binding
    private var lifetime: BridgeInviteLifetime

    @FocusState
    private var emailFocused: Bool
    @FocusState
    private var keyFocus: IosS3KeyField?

    init(
        storage: IosInviteStorage,
        email: Binding<String>,
        keyId: Binding<String>,
        secret: Binding<String>,
        usesOwnKey: Binding<Bool>,
        role: Binding<BridgeMemberRole>,
        lifetime: Binding<BridgeInviteLifetime>
    ) {
        self.storage = storage
        self._email = email
        self._keyId = keyId
        self._secret = secret
        self._usesOwnKey = usesOwnKey
        self._role = role
        self._lifetime = lifetime
    }

    var body: some View {
        VStack(alignment: .leading, spacing: 0) {
            access
            choices
        }
        .padding(.bottom, ThemeSpace.section)
        .onAppear { focusFirstField() }
        .onChange(of: usesOwnKey) { _, usesOwnKey in
            if !usesOwnKey { focusFirstField() }
        }
    }

    private func focusFirstField() {
        if storage == .s3 {
            keyFocus = usesOwnKey ? nil : .id
        }
        else {
            emailFocused = true
        }
    }

    @ViewBuilder
    private var access: some View {
        switch storage {
        case .dropbox:
            emailField(
                Text("Dropbox email"),
                why: Text("The library is shared with this Dropbox account so they can join.")
            )
        case .oneDrive:
            emailField(
                Text("Microsoft account email"),
                why: Text(
                    "The library is shared with this Microsoft account so they can join."
                )
            )
        case .iCloud:
            emailField(
                Text("Apple Account email"),
                why: Text("The library is shared with this Apple Account so they can join.")
            )
        case .s3:
            s3Access
        }
    }

    private func emailField(_ title: Text, why: Text) -> some View {
        IosSection(title, note: why) {
            IosList {
                IosTextField(text: $email, placeholder: Text(verbatim: ""))
                    .textContentType(.emailAddress)
                    .keyboardType(.emailAddress)
                    .textInputAutocapitalization(.never)
                    .autocorrectionDisabled()
                    .focused($emailFocused)
                    .accessibilityLabel(title)
            }
        }
    }

    @ViewBuilder
    private var s3Access: some View {
        if usesOwnKey {
            IosNote(
                Text(
                    "They will use your key. To remove them later, you make a new key for yourself and enter it on each of your devices."
                )
            )
        }
        else {
            IosS3KeyFields(
                keyId: $keyId,
                secret: $secret,
                note: Text("Their own key to the S3 storage, so they can join."),
                focus: $keyFocus
            )
        }
        IosSection {
            IosList {
                IosRow(
                    usesOwnKey ? Text("Use their own key instead") : Text("Use my key instead"),
                    look: .action,
                    press: .runs { usesOwnKey.toggle() }
                )
            }
        }
    }

    private var choices: some View {
        IosSection {
            IosList {
                IosRow(Text("Role")) {
                    IosSegmentedControl(
                        Text("Role"),
                        options: [BridgeMemberRole.member, .admin],
                        selection: $role
                    ) { Text(verbatim: $0.label) }
                }
                IosRow(Text("Invite lasts")) {
                    IosSegmentedControl(
                        Text("Invite lasts"),
                        options: [BridgeInviteLifetime.sevenDays, .thirtyDays],
                        selection: $lifetime
                    ) { $0.words }
                }
            }
        }
    }
}

extension BridgeInviteLifetime {
    /// How long the invite lasts, as the form's choice names it.
    fileprivate var words: Text {
        switch self {
        case .sevenDays: Text("7 days")
        case .thirtyDays: Text("30 days")
        }
    }
}
