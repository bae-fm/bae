import BaeKit
import BaeKitServices
import BaeKitViews
import SwiftUI

/// The invite form: the email of the person's account at the storage, or on
/// S3 a key made for them with the action row that switches to this device's
/// own key (`usesOwnKey`) and back; then the role and how long the invite
/// lasts, each a segmented control in a row. `focusOnOpen` moves the caret
/// to the first field as the form opens.
public struct IosInviteFields: View {
    @CountsBody(IosInviteFields.self)
    private var countsBody

    private let storage: InviteStorage
    private let focusOnOpen: Bool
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

    public init(
        storage: InviteStorage,
        email: Binding<String>,
        keyId: Binding<String>,
        secret: Binding<String>,
        usesOwnKey: Binding<Bool>,
        role: Binding<BridgeMemberRole>,
        lifetime: Binding<BridgeInviteLifetime>,
        focusOnOpen: Bool = true
    ) {
        self.storage = storage
        self.focusOnOpen = focusOnOpen
        self._email = email
        self._keyId = keyId
        self._secret = secret
        self._usesOwnKey = usesOwnKey
        self._role = role
        self._lifetime = lifetime
    }

    public var body: some View {
        VStack(alignment: .leading, spacing: 0) {
            access
            choices
        }
        .padding(.bottom, ThemeSpace.section)
        .onAppear {
            if focusOnOpen { focusFirstField() }
        }
        .onChange(of: usesOwnKey) { _, usesOwnKey in
            if !usesOwnKey { focusFirstField() }
        }
        .countsLayout(countsBody)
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
        let shownOwnKey = usesOwnKey
        IosSection {
            IosList {
                IosRow(
                    usesOwnKey ? Text("Use their own key instead") : Text("Use my key instead"),
                    look: .action,
                    press: .runs { usesOwnKey = !shownOwnKey }
                )
            }
        }
    }

    private var choices: some View {
        IosSection {
            IosList {
                IosRow(Text("Role")) {
                    InviteChoice(
                        Text("Role"),
                        options: [BridgeMemberRole.member, .admin],
                        selection: $role
                    ) { Text(verbatim: $0.label) }
                }
                IosRow(Text("Invite lasts")) {
                    InviteChoice(
                        Text("Invite lasts"),
                        options: [BridgeInviteLifetime.sevenDays, .thirtyDays],
                        selection: $lifetime
                    ) { $0.words }
                }
            }
        }
    }
}

/// A segmented control of one of the form's choices. It reads its binding in
/// its own body, so a tap runs it and the control, not the whole form.
private struct InviteChoice<Option: Hashable>: View {
    @CountsBody(InviteChoice.self)
    private var countsBody

    private let label: Text
    private let options: [Option]
    @Binding
    private var selection: Option
    private let words: (Option) -> Text

    init(
        _ label: Text,
        options: [Option],
        selection: Binding<Option>,
        words: @escaping (Option) -> Text
    ) {
        self.label = label
        self.options = options
        self._selection = selection
        self.words = words
    }

    var body: some View {
        // swiftlint:disable:next redundant_discardable_let
        let _ = countsBody
        IosSegmentedControl(
            label,
            options: options,
            selection: selection,
            onSelect: { selection = $0 },
            words: words
        )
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
