import BaeKit
import Testing

@testable import bae

/// The source a field's menu checks: the field's own source once it has
/// answered, and none while it is still asking.
@MainActor
@Suite("SourceMenuModel.marked")
struct SourceMenuMarkTests {
    private func model(_ wikipedia: BridgeTextRowState) -> SourceMenuModel {
        SourceMenuModel(
            BridgeTextMenu(
                rows: [
                    BridgeTextMenuRow(source: .wikipedia, state: wikipedia),
                    BridgeTextMenuRow(source: .discogs, state: .asking),
                ],
                unreachable: nil
            ),
            pick: { _, _ in }
        )
    }

    @Test("checks nothing while the field's source is asking")
    func askingSourceIsNotChecked() {
        #expect(SourceMenuModel.marked(.wikipedia, in: model(.asking)) == nil)
    }

    @Test("checks the field's source once it has answered")
    func answeredSourceIsChecked() {
        let answered = model(.gives(value: "A bio"))
        #expect(SourceMenuModel.marked(.wikipedia, in: answered) == .wikipedia)
    }

    @Test("keeps the field's source while another source asks")
    func otherAskingSourceKeepsTheCheck() {
        #expect(
            SourceMenuModel.marked(.wikipedia, in: model(.nothing))
                == .wikipedia
        )
    }

    @Test("checks the field's source before core answers at all")
    func noModelKeepsTheCheck() {
        #expect(SourceMenuModel.marked(.wikipedia, in: nil) == .wikipedia)
    }
}
