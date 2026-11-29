import BaeKit
import SwiftUI

/// A release's images, full screen on the backdrop: Close at the top end,
/// the images (`content`, which pages between them) in the middle, and at
/// the foot the shown image's name (`label`) over its place among them
/// (`page` of `count`), which shows only when there is more than one.
struct IosLightbox<Content: View>: View {
    private let label: String
    private let page: Int
    private let count: Int
    private let onClose: () -> Void
    private let content: Content

    init(
        label: String,
        page: Int,
        count: Int,
        onClose: @escaping () -> Void,
        @ViewBuilder content: () -> Content
    ) {
        self.label = label
        self.page = page
        self.count = count
        self.onClose = onClose
        self.content = content()
    }

    var body: some View {
        ZStack {
            Theme.backdrop.ignoresSafeArea()
            content
                .accessibilityLabel(Text(verbatim: label))
                .accessibilitySortPriority(1)
        }
        .overlay(alignment: .topTrailing) {
            Button(action: onClose) {
                Image(systemName: "xmark")
                    .themeIcon(.medium)
                    .foregroundStyle(Theme.onFill)
                    .frame(width: ThemeSize.hitTarget, height: ThemeSize.hitTarget)
                    .background(Theme.scrim, in: Circle())
            }
            .buttonStyle(.plain)
            .accessibilityLabel(Text("Close"))
            // Close is read before the picture, as the board lists it,
            // though it is drawn over it.
            .accessibilitySortPriority(2)
            .padding(.horizontal, ThemeSpace.edge)
        }
        .overlay(alignment: .bottom) {
            caption
        }
        .accessibilityAddTraits(.isModal)
    }

    /// The shown image's name over its place among them.
    private var caption: some View {
        VStack(spacing: 0) {
            Text(verbatim: label)
                .foregroundStyle(Theme.onFill)
            if count > 1 {
                Text("\(page) of \(count)")
                    .foregroundStyle(Theme.onFillSecondary)
            }
        }
        .themeText(.detail)
        .multilineTextAlignment(.center)
        .frame(maxWidth: .infinity)
        .padding(.top, ThemeSpace.group)
        .padding(.horizontal, ThemeSpace.edge)
        .padding(.bottom, ThemeSpace.section + ThemeSpace.fieldInset)
        .accessibilityElement(children: .combine)
    }
}

/// A gallery image that is loading, in its place on the lightbox's stage:
/// a spinner over "Loading the image…".
struct IosLightboxWait: View {
    var body: some View {
        VStack(spacing: ThemeSpace.group) {
            ProgressView()
                .progressViewStyle(.circular)
                .tint(Theme.onFill)
            Text("Loading the image…")
                .themeText(.body)
                .foregroundStyle(Theme.onFillSecondary)
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity)
    }
}

/// A gallery image that did not load or zoom, in its place on the
/// lightbox's stage: "Could not load image", with Retry (`retry`) when
/// trying again can help, and Details (`details`) for core's error behind
/// it.
struct IosLightboxFailure: View {
    private let retry: (() -> Void)?
    private let details: (() -> Void)?

    init(retry: (() -> Void)?, details: (() -> Void)?) {
        self.retry = retry
        self.details = details
    }

    var body: some View {
        IosNotice(
            Text("Could not load image"),
            tone: .danger,
            look: .centeredOnStage,
            primary: retry.map { IosNoticeButton(label: Text("Retry"), action: $0) },
            secondary: details.map { IosNoticeButton(label: Text("Details"), action: $0) }
        )
        .padding(.horizontal, ThemeSpace.edge)
        .frame(maxWidth: .infinity, maxHeight: .infinity)
    }
}
