import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import SwiftUI

/// A release's or a person's pictures, full screen on the image viewer's black: Close at
/// the top end, the pictures (`content`, which pages between them) in the
/// middle, and at the foot the shown picture's name (`label`), with the line
/// for Discogs' data notice (`discogsLine`) when the gallery has one, over the
/// strip of every picture (`strip`), which a lone picture goes without. Before
/// core has read the pictures, when it could not, or when there are none, no
/// picture is shown and `label` is nil: the foot has no caption and the dialog no name. A tap
/// anywhere that is not a picture, a thumbnail, the notice or Close closes
/// it.
public struct IosLightbox<Content: View, Strip: View>: View {
    @CountsBody(IosLightbox.self)
    private var countsBody

    private let label: String?
    private let discogsLine: LightboxDiscogsLine?
    private let onClose: () -> Void
    private let content: Content
    private let strip: Strip?

    public init(
        label: String?,
        discogsLine: LightboxDiscogsLine?,
        onClose: @escaping () -> Void,
        @ViewBuilder content: () -> Content,
        strip: () -> Strip?
    ) {
        self.label = label
        self.discogsLine = discogsLine
        self.onClose = onClose
        self.content = content()
        self.strip = strip()
    }

    public var body: some View {
        ZStack {
            Theme.imageViewer
                .ignoresSafeArea()
                .onTapGesture(perform: onClose)
                .accessibilityHidden(true)
            // Close comes before the picture in the reading order, as the
            // board lists it, and is drawn over it.
            closeButton
                .zIndex(1)
                .accessibilitySortPriority(1)
            // The picture, or its ring or failure, comes before the foot,
            // which VoiceOver would otherwise read first.
            content
                .accessibilitySortPriority(0.5)
        }
        .overlay(alignment: .bottom) {
            foot
        }
        // One dialog element that contains the picture, Close and the foot:
        // the modal trait on each of those three views would leave only the
        // topmost one, the foot, readable.
        .accessibilityElement(children: .contain)
        .accessibilityLabel(label.map { Text(verbatim: $0) } ?? Text(verbatim: ""))
        .accessibilityAddTraits(.isModal)
        .countsLayout(countsBody)
    }

    private var closeButton: some View {
        Button(action: onClose) {
            Image(systemName: "xmark")
                .themeIcon(.medium)
                .foregroundStyle(Theme.onFill)
                .frame(width: ThemeSize.hitTarget, height: ThemeSize.hitTarget)
                .background(Theme.scrim, in: Circle())
        }
        .buttonStyle(.plain)
        .accessibilityLabel(Text("Close"))
        .padding(.horizontal, ThemeSpace.edge)
        .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .topTrailing)
    }

    /// The shown picture's name over the strip.
    private var foot: some View {
        VStack(spacing: 0) {
            if let label {
                VStack(spacing: 0) {
                    Text(verbatim: label)
                        .themeText(.detail)
                        .foregroundStyle(Theme.onFill)
                        .multilineTextAlignment(.center)
                        .frame(maxWidth: .infinity)
                        .padding(.top, ThemeSpace.group)
                        .padding(.horizontal, ThemeSpace.edge)
                    if let discogsLine {
                        IosDiscogsDataNotice(page: discogsLine.page, onStage: true)
                    }
                }
                .padding(.bottom, ThemeSpace.compact)
            }
            if let strip {
                strip
            }
        }
        // The board measures the foot's padding from the screen's edge.
        .padding(.bottom, ThemeSpace.section + ThemeSpace.fieldInset)
        .ignoresSafeArea(.container, edges: .bottom)
        .contentShape(Rectangle())
        .onTapGesture(perform: onClose)
    }
}

extension IosLightbox where Strip == EmptyView {
    /// A lightbox with no strip: a lone picture, or a gallery that has not
    /// read its pictures.
    public init(
        label: String?,
        onClose: @escaping () -> Void,
        @ViewBuilder content: () -> Content
    ) {
        self.init(
            label: label,
            discogsLine: nil,
            onClose: onClose,
            content: content,
            strip: { nil }
        )
    }
}

/// A gallery image that is loading, in its place on the lightbox's stage:
/// the progress ring over "Loading the image…".
public struct IosLightboxWait: View {
    @CountsBody(IosLightboxWait.self)
    private var countsBody

    private let share: RingShare

    /// The ring shows `share`, and turns where nothing counts the wait.
    public init(_ share: RingShare = .turning) {
        self.share = share
    }

    public var body: some View {
        VStack(spacing: ThemeSpace.group) {
            IosProgressRing(share, onStage: true)
            Text("Loading the image…")
                .themeText(.body)
                .foregroundStyle(Theme.onFillSecondary)
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity)
        .countsLayout(countsBody)
    }
}

/// What a person's lightbox says with no picture to show, in the picture's
/// place on its stage, with Done, which closes the lightbox.
public struct IosLightboxMessage: View {
    @CountsBody(IosLightboxMessage.self)
    private var countsBody

    private let message: PersonLightboxMessage
    private let onDone: () -> Void

    public init(_ message: PersonLightboxMessage, onDone: @escaping () -> Void) {
        self.message = message
        self.onDone = onDone
    }

    public var body: some View {
        IosNotice(
            Text(verbatim: message.title),
            subtitle: message.detail.map { Text(verbatim: $0) },
            look: .centeredOnStage,
            primary: IosNoticeButton(label: Text("Done"), action: onDone)
        )
        .padding(.horizontal, ThemeSpace.edge)
        .frame(maxWidth: .infinity, maxHeight: .infinity)
        .countsLayout(countsBody)
    }
}

/// A gallery image that did not load or zoom, in its place on the
/// lightbox's stage: "Could not load image", with Retry (`retry`) when
/// trying again can help, and Details (`details`) for core's error behind
/// it.
public struct IosLightboxFailure: View {
    @CountsBody(IosLightboxFailure.self)
    private var countsBody

    private let retry: (() -> Void)?
    private let details: (() -> Void)?

    public init(retry: (() -> Void)?, details: (() -> Void)?) {
        self.retry = retry
        self.details = details
    }

    public var body: some View {
        IosNotice(
            Text("Could not load image"),
            tone: .danger,
            look: .centeredOnStage,
            primary: retry.map { IosNoticeButton(label: Text("Retry"), action: $0) },
            secondary: details.map { IosNoticeButton(label: Text("Details"), action: $0) }
        )
        .padding(.horizontal, ThemeSpace.edge)
        .frame(maxWidth: .infinity, maxHeight: .infinity)
        .countsLayout(countsBody)
    }
}
