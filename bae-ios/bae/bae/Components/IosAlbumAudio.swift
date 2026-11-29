import BaeKit
import SwiftUI

/// The release's audio as bae read it from its files, such as FLAC ·
/// 44.1 kHz · 16-bit · Stereo: one line in tertiary text at the foot of the
/// album page, after its credits. `spoken` is the line as VoiceOver reads it.
struct IosAlbumAudio: View {
    private let line: String
    private let spoken: String

    init(_ line: String, spoken: String) {
        self.line = line
        self.spoken = spoken
    }

    var body: some View {
        Text(verbatim: line)
            .themeText(.detail)
            .foregroundStyle(Theme.textTertiary)
            .frame(maxWidth: .infinity, alignment: .leading)
            .padding(.top, ThemeSpace.related)
            .padding(.horizontal, ThemeSpace.edge)
            .padding(.bottom, ThemeSpace.section)
            .accessibilityLabel(Text(verbatim: spoken))
    }
}
