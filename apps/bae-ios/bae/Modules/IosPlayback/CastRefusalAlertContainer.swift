import BaeKit
import BaeKitServices
import BaeKitViews
import IosComponents
import IosServices
import SwiftUI

/// Why the receiver of the last cast refused it, as an alert over the open
/// library titled with the receiver's name, while the Play on sheet, which
/// says it itself, is closed.
public struct CastRefusalAlertContainer: View {

    public init() {}
    @CountsBody(CastRefusalAlertContainer.self)
    private var countsBody

    @Environment(CastStart.self)
    private var castStart
    @Environment(PlaybackScreens.self)
    private var screens

    public var body: some View {
        Group {
            if !screens.isCastPickerOpen, let refusal = castStart.refusal {
                IosAlert(
                    String(localized: "Could not play on \(refusal.receiver)"),
                    message: refusal.error.line,
                    isPresented: Binding(
                        get: { true },
                        set: { if !$0 { castStart.dismissRefusal() } }
                    ),
                    buttons: [IosAlertButton(String(localized: "OK"), preferred: true)]
                ) {
                    if let detail = refusal.error.detail {
                        IosErrorDetails(detail)
                    }
                }
            }
        }
        .countsLayout(countsBody)
    }
}
