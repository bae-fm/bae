import BaeKit
import BaeKitViews
import SwiftUI

/// The library's restore code on the Sync page: the code in a list, hidden
/// but for its first two groups and its last until the person shows it
/// (`shown`), with Show code (Hide once shown), Copy and Print as rows under
/// it, and what the code is for in the note under the list, which depends on
/// where the library is kept (`location`). `groups` is the code as the list
/// shows it: core's masked groups, or the whole code in groups of four.
public struct IosRestoreCode: View {
    @CountsBody(IosRestoreCode.self)
    private var countsBody

    private let groups: String
    private let isShown: Bool
    private let location: BridgeStorageLocation
    private let onShow: () -> Void
    private let onHide: () -> Void
    private let onCopy: () -> Void
    private let onPrint: () -> Void

    public init(
        groups: String,
        shown: Bool,
        location: BridgeStorageLocation,
        onShow: @escaping () -> Void,
        onHide: @escaping () -> Void,
        onCopy: @escaping () -> Void,
        onPrint: @escaping () -> Void
    ) {
        self.groups = groups
        self.isShown = shown
        self.location = location
        self.onShow = onShow
        self.onHide = onHide
        self.onCopy = onCopy
        self.onPrint = onPrint
    }

    public var body: some View {
        IosSection(Text("Restore code"), note: note) {
            IosList {
                code
                IosRow(
                    isShown ? Text("Hide") : Text("Show code"),
                    look: .action,
                    press: .runs(isShown ? onHide : onShow)
                )
                IosRow(Text("Copy"), look: .action, press: .runs(onCopy))
                IosRow(Text("Print"), look: .action, press: .runs(onPrint))
            }
        }
        .countsLayout(countsBody)
    }

    @ViewBuilder
    private var code: some View {
        let text = Text(AttributedString(restoreCodeGroups: groups))
            .themeText(.mono)
            .foregroundStyle(Theme.textPrimary)
            .multilineTextAlignment(.leading)
            // Every group of the code shows, on as many lines as it takes.
            .fixedSize(horizontal: false, vertical: true)
            .frame(maxWidth: .infinity, alignment: .leading)
            .padding(.vertical, ThemeSpace.fieldInset)
            .padding(.horizontal, ThemeSpace.edge)
        if isShown {
            // The shown code reads as its groups, as on Android, under the
            // section's Restore code title.
            text.textSelection(.enabled)
        }
        else {
            // A picture of the code, not words to read out: the dots say
            // nothing, and the code stays hidden until Show code.
            text
                .accessibilityElement(children: .ignore)
                .accessibilityLabel(Text("Restore code, partly hidden"))
                .accessibilityAddTraits(.isImage)
        }
    }

    /// What the code is for, then on S3 that the key is needed too, which the
    /// code doesn't carry, as one note.
    private var note: Text {
        if case .computer(let name) = LibraryHome(location) {
            return Text(verbatim: KeptLibraryWords.restoreCodeUse(name))
        }
        let use = String(
            localized:
                "Print this code or save it in a password manager. It gets you back into your library if you lose all your devices."
        )
        guard case .s3 = location else { return Text(verbatim: use) }
        let key = String(localized: "You will also need your S3 access key and secret.")
        return Text(verbatim: "\(use) \(key)")
    }
}
