import BaeKit
import SwiftUI
import UIKit

/// What an invite's sheet shows while the invite runs.
enum IosInviteStage {
    /// Sync is sharing the library with the address: `message` over a moving
    /// bar.
    case sharing(message: Text)
    /// Something keeps the sharing waiting: why in the danger tone, with
    /// the error behind it in mono when there is one.
    case held(why: Text, detail: String?)
    /// The code can't show until this device is online: the `message`
    /// alone.
    case waiting(message: Text)
    /// The invite is shared: the code to scan or enter on the other device.
    case code(String)
}

/// What an invite's sheet shows by its `stage`, and Cancel invite under it,
/// which ends the invite from any stage and asks first (`onCancel`). `extra` is what belongs under the code, such as an
/// S3 key's notes and a failure.
struct IosInvite<Extra: View>: View {
    private let stage: IosInviteStage
    private let onCancel: () -> Void
    private let extra: Extra

    init(
        stage: IosInviteStage,
        onCancel: @escaping () -> Void,
        @ViewBuilder extra: () -> Extra
    ) {
        self.stage = stage
        self.onCancel = onCancel
        self.extra = extra()
    }

    var body: some View {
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
    }

    @ViewBuilder
    private var shown: some View {
        switch stage {
        case .sharing(let message):
            VStack(alignment: .leading, spacing: ThemeSpace.related) {
                message
                    .themeText(.body)
                    .foregroundStyle(Theme.textPrimary)
                    .multilineTextAlignment(.leading)
                IosMovingBar()
                    .frame(height: 4)
            }
            .frame(maxWidth: .infinity, alignment: .leading)
            .accessibilityElement(children: .combine)
        case .held(let why, let detail):
            VStack(spacing: ThemeSpace.related) {
                why
                    .themeText(.body)
                    .foregroundStyle(Theme.danger)
                if let detail {
                    Text(verbatim: detail)
                        .themeText(.mono)
                        .foregroundStyle(Theme.textSecondary)
                        .textSelection(.enabled)
                }
            }
        case .waiting(let message):
            message
                .themeText(.body)
                .foregroundStyle(Theme.textSecondary)
        case .code(let code):
            IosScanCode(Text("Scan or enter the code on their device."), qr: code) {
                IosButton(Text("Copy code"), icon: "doc.on.doc", kind: .plain) {
                    Pasteboard.copy(code)
                }
                ShareLink(item: code) {
                    IosButtonLabel(Text("Share"), icon: "square.and.arrow.up")
                }
                .iosButtonStyle(.plain)
            }
        }
    }
}

extension IosInvite where Extra == EmptyView {
    init(stage: IosInviteStage, onCancel: @escaping () -> Void) {
        self.init(stage: stage, onCancel: onCancel) { EmptyView() }
    }
}

/// A 4-point track with its fill moving across it, for a wait that counts
/// nothing.
private struct IosMovingBar: UIViewRepresentable {
    @Environment(\.accentChoice)
    private var accent
    @Environment(\.colorScheme)
    private var colorScheme

    func makeUIView(context _: Context) -> IosBarTrackView {
        let track = IosBarTrackView(thickness: 4)
        track.share = nil
        return track
    }

    func updateUIView(_ track: IosBarTrackView, context _: Context) {
        track.accent = UIColor(accent.color(in: colorScheme))
    }
}
