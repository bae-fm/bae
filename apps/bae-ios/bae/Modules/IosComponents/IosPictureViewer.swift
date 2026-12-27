import BaeKit
import BaeKitViews
import SwiftUI

/// A picture of a person opened from the pictures sheet, full screen on the
/// image viewer's black: Close at the top start, the picture (`picture`)
/// across the screen's width, where it is from (`from`) under it, and its
/// `actions` at the foot, spread across the width, or centred when there is
/// one.
public struct IosPictureViewer<Picture: View>: View {
    @CountsBody(IosPictureViewer.self)
    private var countsBody

    /// An action at the foot: its words in the accent, dimmed while `off`.
    public struct Action {
        let label: Text
        var off = false
        let run: () -> Void

        public init(
            label: Text,
            off: Bool = false,
            run: @escaping () -> Void
        ) {
            self.label = label
            self.off = off
            self.run = run
        }
    }

    private let from: Text?
    private let discogsPage: URL?
    private let actions: [Action]
    private let onClose: () -> Void
    private let picture: Picture

    /// `from` says where the picture is from, under it; a picture from
    /// Discogs has `discogsPage`, which its data notice opens there.
    public init(
        from: Text?,
        discogsPage: URL?,
        actions: [Action],
        onClose: @escaping () -> Void,
        @ViewBuilder picture: () -> Picture
    ) {
        self.from = from
        self.discogsPage = discogsPage
        self.actions = actions
        self.onClose = onClose
        self.picture = picture()
    }

    public var body: some View {
        ZStack {
            Theme.imageViewer
                .ignoresSafeArea()
                .accessibilityHidden(true)
            VStack(spacing: ThemeSpace.group) {
                picture
                VStack(spacing: 0) {
                    if let from {
                        from
                            .themeText(.detail)
                            .foregroundStyle(Theme.onFillSecondary)
                    }
                    if let discogsPage {
                        IosDiscogsDataNotice(page: discogsPage, onStage: true)
                    }
                }
            }
            .frame(maxHeight: .infinity)
            closeButton
            HStack(spacing: 0) {
                if actions.count == 1 { Spacer(minLength: 0) }
                ForEach(actions.indices, id: \.self) { index in
                    if index > 0 { Spacer(minLength: ThemeSpace.group) }
                    action(actions[index])
                }
                if actions.count == 1 { Spacer(minLength: 0) }
            }
            .frame(maxWidth: .infinity)
            .padding(.horizontal, ThemeSpace.edge)
            .padding(.bottom, ThemeSpace.section)
            .frame(maxHeight: .infinity, alignment: .bottom)
        }
        .accessibilityElement(children: .contain)
        .accessibilityAddTraits(.isModal)
        .countsLayout(countsBody)
    }

    private var closeButton: some View {
        Button(action: onClose) {
            Image(systemName: "xmark")
                .themeIcon(.large)
                .foregroundStyle(Theme.onFill)
                .frame(width: ThemeSize.hitTarget, height: ThemeSize.hitTarget)
        }
        .buttonStyle(.plain)
        .accessibilityLabel(Text("Close"))
        .padding(.horizontal, ThemeSpace.edge)
        .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .topLeading)
    }

    private func action(_ action: Action) -> some View {
        Button(action: action.run) {
            action.label
                .frame(minHeight: ThemeSize.hitTarget)
                .contentShape(.rect)
        }
        // IosButton's plain look leaves a disabled button undimmed, so the
        // off opacity dims an off action once, as the board draws it.
        .iosButtonStyle(.plain)
        .disabled(action.off)
        .opacity(action.off ? ThemeOpacity.off : 1)
    }
}
