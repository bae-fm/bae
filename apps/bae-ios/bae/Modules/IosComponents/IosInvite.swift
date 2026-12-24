import BaeKit
import BaeKitViews
import SwiftUI

/// What an invite's sheet shows while the invite runs.
public enum IosInviteStage {
    /// Sync is sharing the library with the address: `message` over a moving
    /// bar.
    case sharing(message: String)
    /// Something keeps the sharing waiting: a notice of why, with Details
    /// when there is an error behind it to open (`details`).
    case held(why: Text, details: (() -> Void)?)
    /// The code can't show until this device is online: the `message`
    /// alone.
    case waiting(message: Text)
    /// The invite is shared: the code to scan or enter on the other device.
    case code(String)
}

/// What an invite's sheet shows by its `stage`, and Cancel invite under it,
/// which ends the invite from any stage and asks first (`onCancel`). `extra` is what belongs under the code, such as an
/// S3 key's notes and a failure.
public struct IosInvite<Extra: View>: View {
    @CountsBody(IosInvite.self)
    private var countsBody

    private let stage: IosInviteStage
    private let onCancel: () -> Void
    private let extra: Extra

    public init(
        stage: IosInviteStage,
        onCancel: @escaping () -> Void,
        @ViewBuilder extra: () -> Extra
    ) {
        self.stage = stage
        self.onCancel = onCancel
        self.extra = extra()
    }

    public var body: some View {
        VStack(spacing: ThemeSpace.section) {
            VStack(spacing: ThemeSpace.related) {
                shown
                extra
            }
            .frame(maxWidth: .infinity)
            IosButton(Text("Cancel invite"), kind: .plain, action: onCancel)
        }
        .padding(.top, ThemeSpace.section)
        .padding(.horizontal, ThemeSpace.page)
        .padding(.bottom, ThemeSpace.page)
        .multilineTextAlignment(.center)
        .countsLayout(countsBody)
    }

    @ViewBuilder
    private var shown: some View {
        switch stage {
        case .sharing(let message):
            IosProgress(message: message)
        case .held(let why, let details):
            IosNotice(
                why,
                tone: .danger,
                look: .quiet,
                secondary: details.map { IosNoticeButton(label: Text("Details"), action: $0) }
            )
        case .waiting(let message):
            message
                .themeText(.body)
                .foregroundStyle(Theme.textSecondary)
        case .code(let code):
            IosScanCode(Text("Scan or enter the code on their device."), qr: code, code: code)
        }
    }
}
