import BaeKit
import BaeKitViews
import SwiftUI

/// A scrim over the window with the content in the sheet face, at its own
/// size in the middle of the window: the document viewer and the audio
/// preview. A sheet is a system sheet instead (`UiStore.presentSheet`).
public struct MacModal<Content: View>: View {
    @CountsBody(MacModal.self)
    private var countsBody

    let onDismiss: () -> Void
    private let content: () -> Content
    @FocusState
    private var focused: Bool

    public init(
        onDismiss: @escaping () -> Void,
        @ViewBuilder content: @escaping () -> Content
    ) {
        self.onDismiss = onDismiss
        self.content = content
    }

    public var body: some View {
        ZStack {
            MacScrim()
                .onTapGesture { onDismiss() }
            content()
                .sheetFace()
                .focusable()
                .focusEffectDisabled()
                .focused($focused)
                .onKeyPress(.escape) {
                    onDismiss()
                    return .handled
                }
                .onAppear { focused = true }
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity)
        .countsLayout(countsBody)
    }
}
