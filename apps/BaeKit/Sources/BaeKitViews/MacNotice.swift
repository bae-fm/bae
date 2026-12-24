import BaeKit
import SwiftUI

/// A notice's button, such as Retry: at the right of the title's line,
/// Details first when the notice has both.
public struct ErrorAction {
    /// One target of a menu action.
    public struct Choice {
        fileprivate let title: String
        fileprivate let perform: () -> Void

        public init(verbatim title: String, perform: @escaping () -> Void) {
            self.title = title
            self.perform = perform
        }
    }

    fileprivate enum Kind {
        case button(() -> Void)
        case menu([Choice])
    }

    fileprivate let title: Text
    fileprivate let isDisabled: Bool
    fileprivate let shortcut: KeyboardShortcut?
    fileprivate let kind: Kind

    /// `shortcut` presses the button from anywhere in the window, such as
    /// Escape for a Cancel that leaves the screen.
    public init(
        _ title: LocalizedStringKey = "Retry",
        isDisabled: Bool = false,
        shortcut: KeyboardShortcut? = nil,
        perform: @escaping () -> Void
    ) {
        self.title = Text(title)
        self.isDisabled = isDisabled
        self.shortcut = shortcut
        self.kind = .button(perform)
    }

    /// A choice of targets, such as each album that holds a release.
    public init(_ title: LocalizedStringKey, choices: [Choice]) {
        self.title = Text(title)
        self.isDisabled = false
        self.shortcut = nil
        self.kind = .menu(choices)
    }

    /// A label already in the person's language.
    public init(
        verbatim title: String,
        isDisabled: Bool = false,
        perform: @escaping () -> Void
    ) {
        self.title = Text(verbatim: title)
        self.isDisabled = isDisabled
        self.shortcut = nil
        self.kind = .button(perform)
    }
}

/// Where a paragraph notice's buttons go.
public enum NoticeButtons {
    /// On the title's line at the right, the words wrapping beside them.
    case inline
    /// On a line of their own under the words, in line with them: for a long
    /// button in a narrow place. The × stays on the title's line.
    case below
}

/// What opens a notice's details.
public enum NoticeDetailsOpening {
    /// A Details button among the notice's buttons.
    case button
    /// A click on the notice's row; it has no Details button. For a list of
    /// problems, where each row is the whole way in. The row is the title;
    /// what to do and the causes are in what it opens.
    case row
}

/// A user-facing error as a notice: the tone's glyph, then either the error's
/// line or a title the caller words with what to do under it, and buttons. The
/// notice never shows the error itself: when there is a detail, its Details
/// button opens the causes in an alert, with Copy details. The buttons sit at
/// the right of the title's line: Details first, then the secondary button,
/// such as Cancel, then the action.
public struct MacNotice: View {
    @CountsBody(MacNotice.self)
    private var countsBody

    private enum Heading {
        case line(DisplayError)
        /// `listed` is what the advice is about, such as file names, one a
        /// line under it.
        case titled(
            String,
            advice: String?,
            listed: [String],
            error: DisplayError?
        )
    }

    private let heading: Heading
    private let tone: StatusTone
    private let look: NoticeLook
    private let action: ErrorAction?
    private let secondary: ErrorAction?
    private let leave: ErrorAction?
    private let buttons: NoticeButtons
    private let detailsOpening: NoticeDetailsOpening
    private let onDismiss: (() -> Void)?
    #if canImport(AppKit)
        private var showErrorDetails = ErrorDetailsOpener()
    #endif

    /// A notice showing the error's line; its Details, when the error has a
    /// detail, opens the line as the title over the causes.
    public init(
        error: DisplayError,
        tone: StatusTone = .danger,
        look: NoticeLook = .filled,
        action: ErrorAction? = nil,
        secondary: ErrorAction? = nil,
        buttons: NoticeButtons = .inline,
        detailsOpening: NoticeDetailsOpening = .button,
        onDismiss: (() -> Void)? = nil
    ) {
        self.heading = .line(error)
        self.tone = tone
        self.look = look
        self.action = action
        self.secondary = secondary
        self.leave = nil
        self.buttons = buttons
        self.detailsOpening = detailsOpening
        self.onDismiss = onDismiss
    }

    /// A notice titled in the caller's words, with `advice` under it. The
    /// error's line isn't shown unless `advice` is that line, and Details
    /// leads its causes with a line the notice doesn't show. With no error
    /// there is no Details: the title and advice are the whole notice. A
    /// notice whose details open from its row (`detailsOpening: .row`) shows
    /// the title alone; the advice is the message of what the row opens.
    public init(
        title: String,
        advice: String?,
        error: DisplayError?,
        tone: StatusTone = .danger,
        look: NoticeLook = .filled,
        action: ErrorAction? = nil,
        secondary: ErrorAction? = nil,
        buttons: NoticeButtons = .inline,
        detailsOpening: NoticeDetailsOpening = .button,
        onDismiss: (() -> Void)? = nil
    ) {
        self.heading = .titled(
            title,
            advice: advice,
            listed: [],
            error: error
        )
        self.tone = tone
        self.look = look
        self.action = action
        self.secondary = secondary
        self.leave = nil
        self.buttons = buttons
        self.detailsOpening = detailsOpening
        self.onDismiss = onDismiss
    }

    /// A centred notice that fills a screen, titled in the caller's words
    /// with `advice` under it, whose only way back is `leave`: it comes first
    /// in the row, before Details, as the boards of a failed reset draw it.
    public init(
        title: String,
        advice: String?,
        error: DisplayError?,
        action: ErrorAction?,
        leave: ErrorAction
    ) {
        self.heading = .titled(
            title,
            advice: advice,
            listed: [],
            error: error
        )
        self.tone = .danger
        self.look = .centered
        self.action = action
        self.secondary = nil
        self.leave = leave
        self.buttons = .inline
        self.detailsOpening = .button
        self.onDismiss = nil
    }

    public var body: some View {
        Group {
            #if canImport(AppKit)
                laidOut.errorDetailsAlert(showErrorDetails.presented)
            #else
                laidOut
            #endif
        }
        .countsLayout(countsBody)
    }

    @ViewBuilder
    private var laidOut: some View {
        switch look {
        case .filled, .quiet:
            row
        case .centered, .centeredOnStage:
            centered
        }
    }

    private var row: some View {
        rowOpeningDetails(rowContent)
    }

    private var rowContent: some View {
        Group {
            if tone.symbol != nil {
                MacItem {
                    StatusGlyph(tone)
                        .font(Self.glyphFont)
                        .accessibilityHidden(true)
                } content: {
                    titleLine
                }
            }
            else {
                titleLine
            }
        }
        .frame(maxWidth: .infinity, alignment: .leading)
        .notice(tone, look: look)
    }

    /// The glyph is 1.19 times the notice's text, which the boards draw it at.
    private static var glyphFont: Font { glyphFont(scaledTo: .body) }

    /// The glyph at 1.19 times the size of `text`, the words beside it.
    private static func glyphFont(scaledTo text: ThemeText) -> Font {
        #if canImport(AppKit)
            .system(size: text.macOSSize * 1.19, weight: .semibold)
        #else
            ThemeIcon.medium.font
        #endif
    }

    /// The words, wrapping, with the buttons at the right on the title's line,
    /// or under the words when the notice puts them `below`.
    private var titleLine: some View {
        // The tops line up, as the board lays the line out. Lined up by
        // text baseline, the line would grow by what the title's baseline
        // and the button's differ.
        HStack(alignment: .top, spacing: ThemeSpace.group) {
            // VoiceOver reads the words, then the buttons at the line's
            // end, then the buttons below; by where they sit, it would read
            // the line's end between the title and the line under it.
            VStack(alignment: .leading, spacing: ThemeSpace.inline) {
                wordsOpeningDetails
                    .accessibilitySortPriority(2)
                if buttons == .below, hasChoiceButtons {
                    choiceButtons.padding(
                        .top,
                        look == .quiet ? ThemeSpace.inline : ThemeSpace.related
                    )
                }
            }
            .frame(maxWidth: .infinity, alignment: .leading)
            if (buttons == .inline && hasChoiceButtons) || onDismiss != nil {
                // The dismiss box reaches `related` into this gap, so the
                // glyph and the buttons sit a group space apart, as the
                // board draws them.
                HStack(spacing: ThemeSpace.group) {
                    if buttons == .inline {
                        // A 24 pt button is 8 pt taller than the title's 16 pt
                        // line and reaches 4 pt past it on each side, into
                        // the notice's padding, so a notice with a button is
                        // as tall as one without.
                        choiceButtons.padding(
                            .vertical,
                            -ThemeSpace.inline
                        )
                    }
                    if let onDismiss {
                        dismissButton(onDismiss)
                    }
                }
                .fixedSize()
                .accessibilitySortPriority(1)
            }
        }
        .accessibilityElement(children: .contain)
    }

    /// The words, which VoiceOver reads as the button that opens the
    /// details when a click on the row opens them.
    @ViewBuilder
    private var wordsOpeningDetails: some View {
        #if canImport(AppKit)
            if opensFromRow, let details {
                words
                    .accessibilityAddTraits(.isButton)
                    .accessibilityAction(named: Text("Details")) {
                        showErrorDetails(details)
                    }
            }
            else {
                words
            }
        #else
            words
        #endif
    }

    @ViewBuilder
    private var words: some View {
        switch heading {
        case .line(let error):
            Text(error.line)
                .themeText(.body)
                .foregroundStyle(
                    tone == .neutral
                        ? look.secondaryText
                        : Theme.textPrimary
                )
        case .titled(let title, let advice, let listed, _):
            let shownAdvice = opensFromRow ? nil : advice
            Text(verbatim: title)
                .themeText(shownAdvice == nil ? .body : .strong)
            if let shownAdvice {
                Text(verbatim: shownAdvice)
                    .themeText(.body)
                    .foregroundStyle(look.secondaryText)
            }
            ForEach(Array(listed.enumerated()), id: \.offset) { _, line in
                Text(verbatim: line)
                    .themeText(.mono)
                    .lineLimit(1)
                    .truncationMode(.middle)
            }
        }
    }

    /// The row opens the details, so its words are the title alone.
    private var opensFromRow: Bool {
        detailsOpening == .row && details != nil
    }

    private var hasChoiceButtons: Bool {
        (details != nil && detailsOpening == .button) || secondary != nil
            || action != nil
    }

    /// Details, when it is a button, then the secondary button, then the
    /// action.
    private var choiceButtons: some View {
        HStack(spacing: ThemeSpace.related) {
            if let details, detailsOpening == .button {
                if buttons == .below {
                    // Under the words Details pulls out by its padding, so its
                    // text lines up with the words above.
                    detailsButton(details)
                        .padding(.leading, -ThemeSpace.group)
                }
                else {
                    detailsButton(details)
                }
            }
            if let secondary {
                actionButton(secondary)
            }
            if let action {
                actionButton(action)
            }
        }
        .fixedSize()
    }
}

/// The notice's buttons, its centred layout and its details.
extension MacNotice {
    /// Takes the notice away without fixing what it reports.
    private func dismissButton(_ onDismiss: @escaping () -> Void) -> some View {
        Button(action: onDismiss) {
            Image(systemName: "xmark")
                .themeIcon(.medium)
                .foregroundStyle(Theme.textTertiary)
                .frame(width: ThemeSize.hitTarget, height: ThemeSize.hitTarget)
                .contentShape(Rectangle())
                // The box reaches past the row's inset and the title's line,
                // so the glyph sits at the inset and the row stays one line.
                .padding(.horizontal, -ThemeSpace.related)
                .padding(.vertical, -(ThemeSpace.compact))
        }
        .buttonStyle(.accentBorderless)
        .help("Dismiss")
        .accessibilityLabel(Text("Dismiss"))
    }

    /// A click anywhere on the row opens the details, for a notice whose
    /// details open from its row; the buttons inside it keep their own clicks.
    /// VoiceOver reads the words as that button (`wordsOpeningDetails`).
    @ViewBuilder
    fileprivate func rowOpeningDetails(_ content: some View) -> some View {
        #if canImport(AppKit)
            if detailsOpening == .row, let details {
                content
                    .contentShape(Rectangle())
                    .onTapGesture { showErrorDetails(details) }
            }
            else {
                content
            }
        #else
            content
        #endif
    }
}

extension MacNotice {
    /// A filled notice about the things it names: `title`, `advice` under
    /// it, then each of `listed` in the mono face on a line cut at its end.
    public init(
        title: String,
        advice: String,
        listed: [String],
        tone: StatusTone,
        action: ErrorAction
    ) {
        self.heading = .titled(
            title,
            advice: advice,
            listed: listed,
            error: nil
        )
        self.tone = tone
        self.look = .filled
        self.action = action
        self.secondary = nil
        self.leave = nil
        self.buttons = .inline
        self.detailsOpening = .button
        self.onDismiss = nil
    }

    /// The centred layout: the glyph and the title in one row, with the
    /// buttons in a row under it: Details, the secondary button, the action.
    private var centered: some View {
        let onStage = look == .centeredOnStage
        guard let secondaryColor = centeredSecondary else {
            preconditionFailure("only a centred notice lays out centred")
        }
        // Under advice the title is the line to read; a title alone stays
        // grey, like the glyph and buttons beside it.
        let hasAdvice: Bool
        if case .titled(_, _?, _, _) = heading {
            hasAdvice = true
        }
        else {
            hasAdvice = false
        }
        let titleColor =
            onStage
            ? Theme.onFillSecondary
            : hasAdvice ? Theme.textPrimary : secondaryColor
        return VStack(spacing: ThemeSpace.group) {
            // The glyph is centred on the title's first line and takes no
            // more height than the line, as the board draws it: a glyph in
            // the line's baseline row would add its own ascent above the
            // words.
            HStack(alignment: .top, spacing: ThemeSpace.compact) {
                Group {
                    if onStage, let symbol = tone.symbol {
                        Image(systemName: symbol)
                            .font(Self.glyphFont(scaledTo: .heading))
                            .foregroundStyle(Theme.onFillSecondary)
                    }
                    else {
                        StatusGlyph(tone, muted: true)
                            .font(Self.glyphFont(scaledTo: .heading))
                    }
                }
                .frame(height: ThemeText.heading.macOSLine)
                .accessibilityHidden(true)
                Text(verbatim: centeredTitle)
                    .themeText(.heading)
                    .foregroundStyle(titleColor)
                    .multilineTextAlignment(.center)
            }
            if case .titled(_, let advice?, _, _) = heading {
                Text(verbatim: advice)
                    .themeText(.body)
                    .foregroundStyle(secondaryColor)
                    .multilineTextAlignment(.center)
            }
            HStack(spacing: ThemeSpace.group) {
                if let leave {
                    actionButton(leave)
                }
                if let details {
                    detailsButton(details)
                }
                if let secondary {
                    actionButton(secondary)
                }
                if let action {
                    actionButton(action)
                }
            }
        }
        .frame(maxWidth: .infinity)
        .notice(tone, look: look)
    }

    /// The title as the boards draw it: a core line loses its closing
    /// period, and a title the caller worded stays as written.
    private var centeredTitle: String {
        switch heading {
        case .line(let error):
            error.line.hasSuffix(".")
                ? String(error.line.dropLast()) : error.line
        case .titled(let title, _, _, _): title
        }
    }

    /// Details opens an alert, which only AppKit has; the iOS app has no
    /// screens that show a notice.
    @ViewBuilder
    private func detailsButton(_ details: ErrorDetails) -> some View {
        #if canImport(AppKit)
            MacButton("Details", kind: .borderless) {
                showErrorDetails(details)
            }
            .muted(isMuted(borderless: true))
            .stage(look == .centeredOnStage)
        #endif
    }

    @ViewBuilder
    private func actionButton(_ action: ErrorAction) -> some View {
        switch action.kind {
        case .button(let perform):
            MacButton(kind: .secondary, action: perform) {
                actionLabel(action)
            }
            .tinted(look == .filled)
            .muted(isMuted(borderless: false))
            .stage(look == .centeredOnStage)
            .disabled(action.isDisabled)
            .keyboardShortcut(action.shortcut)
        case .menu(let choices):
            #if os(macOS)
                MacButton(
                    kind: .secondary,
                    menu: {
                        for choice in choices {
                            MacMenuItem(
                                verbatim: choice.title,
                                action: choice.perform
                            )
                        }
                    }
                ) {
                    action.title
                }
                .tinted(look == .filled)
                .muted(isMuted(borderless: false))
                .stage(look == .centeredOnStage)
                .fixedSize()
                .disabled(action.isDisabled)
            #else
                colouredButton(
                    Menu {
                        ForEach(choices.indices, id: \.self) { index in
                            Button(
                                choices[index].title,
                                action: choices[index].perform
                            )
                        }
                    } label: {
                        action.title
                    }
                    .menuStyle(.button)
                    .fixedSize()
                )
                .disabled(action.isDisabled)
            #endif
        }
    }

    /// The action's words. A centred notice's Retry takes the grey of the
    /// words beside it, inside the control fill; the button style sets the
    /// primary colour, so the colour goes on the words.
    @ViewBuilder
    private func actionLabel(_ action: ErrorAction) -> some View {
        if let centeredSecondary {
            action.title.foregroundStyle(centeredSecondary)
        }
        else {
            action.title
        }
    }

    /// The grey a centred notice draws its secondary words and its Retry
    /// in: the screen's secondary text, or the stage's on the image viewer's
    /// stage. `nil` for a notice that is not centred.
    private var centeredSecondary: Color? {
        switch look {
        case .filled, .quiet: nil
        case .centered, .centeredOnStage: look.secondaryText
        }
    }

    /// A button in the notice: a borderless one (Details) in the accent,
    /// apart from a centred notice's grey title; a bordered one (Retry) in
    /// the plain button look, white on the control grey, with no tint. In a
    /// failed view's centred notice Retry takes the grey of the words beside
    /// it; on a stage both take the stage's secondary text.
    /// Whether a notice's button reads in the grey of the words beside it: a
    /// centred notice's Retry, and its borderless Details on a stage.
    private func isMuted(borderless: Bool) -> Bool {
        centeredSecondary != nil && (look == .centeredOnStage || !borderless)
    }

    /// A button that is not a component, in the colour a centred notice's
    /// words take.
    @ViewBuilder
    private func colouredButton(_ button: some View) -> some View {
        if let tone = centeredSecondary, isMuted(borderless: false) {
            button.foregroundStyle(tone).tint(tone)
        }
        else {
            button
        }
    }

    private var details: ErrorDetails? {
        switch heading {
        case .line(let error): ErrorDetails(error: error)
        case .titled(let title, let advice, _, let error?):
            ErrorDetails(title: title, advice: advice, error: error)
        case .titled(_, _, _, nil): nil
        }
    }
}

extension DisplayError {
    /// Retry for this failure, running `perform`: nil when core says making
    /// the same call again can't get past it, so the notice offers none.
    public func retryAction(
        isDisabled: Bool = false,
        perform: @escaping () -> Void
    ) -> ErrorAction? {
        offersRetry
            ? ErrorAction(isDisabled: isDisabled, perform: perform) : nil
    }
}
