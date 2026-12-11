import BaeKit
import BaeKitViews
import SwiftUI

/// The album page's upload line, under the header: the phase's words
/// (`phase`), such as Queued to upload while the files wait, and a missing
/// original (`missing`, the file's name) as a quiet warning notice that
/// names it.
public struct IosUploadLine: View {
    @CountsBody(IosUploadLine.self)
    private var countsBody

    private let phase: String
    private let missing: String?

    public init(phase: String, missing: String?) {
        self.phase = phase
        self.missing = missing
    }

    public var body: some View {
        VStack(alignment: .leading, spacing: ThemeSpace.compact) {
            Text(verbatim: phase)
                .themeText(.detail)
                .foregroundStyle(Theme.textSecondary)
            if let missing {
                IosNotice(
                    Text("\(missing) is missing"),
                    subtitle: Text("Restore it to finish uploading."),
                    tone: .warning,
                    look: .quiet
                )
            }
        }
        .frame(maxWidth: .infinity, alignment: .leading)
        .padding(.horizontal, ThemeSpace.edge)
        .padding(.bottom, ThemeSpace.group)
        .countsLayout(countsBody)
    }
}
