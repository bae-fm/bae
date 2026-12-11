import BaeKit
import BaeKitViews
import SwiftUI

/// A preset's label in the settings list: its name.
struct SavePresetSummaryRow: View {
    @CountsBody(SavePresetSummaryRow.self)
    private var countsBody

    let preset: BridgeSavePreset

    var body: some View {
        HStack(alignment: .center) {
            Text(preset.name)
                .themeText(.body)
            Spacer()
        }
        .countsLayout(countsBody)
    }
}
