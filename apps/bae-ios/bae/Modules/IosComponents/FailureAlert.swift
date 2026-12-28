import BaeKit
import BaeKitViews
import SwiftUI

/// A failure as an alert over the whole screen: a bug, which asks for the
/// causes in a bug report; a failure with Retry beside Cancel when making
/// the same call again can get past it (`retry`); or a failure with OK. Each
/// offers its causes to copy when the error says more than its line. The
/// alert's title is that line, so the causes follow it, unless `title` names
/// what failed: then the line is the message under it.
public struct FailureAlert: View {
    @CountsBody(FailureAlert.self)
    private var countsBody

    private let error: DisplayError
    private let title: String?
    private let retry: (() -> Void)?
    @Binding
    private var isPresented: Bool

    public init(
        _ error: DisplayError,
        title: String? = nil,
        retry: (() -> Void)? = nil,
        isPresented: Binding<Bool>
    ) {
        self.error = error
        self.title = title
        self.retry = retry
        self._isPresented = isPresented
    }

    public var body: some View {
        Group {
            if error.isBug {
                IosAlert(
                    title ?? error.line,
                    message: String(localized: "Copy the details and send them with a bug report."),
                    isPresented: $isPresented,
                    buttons: [IosAlertButton(String(localized: "OK"), preferred: true)]
                ) {
                    details
                }
            }
            else if let retry {
                IosAlert(
                    title ?? error.line,
                    message: message,
                    isPresented: $isPresented,
                    buttons: [
                        IosAlertButton(String(localized: "Cancel")),
                        IosAlertButton(String(localized: "Retry"), preferred: true, action: retry),
                    ]
                ) {
                    details
                }
            }
            else {
                IosAlert(
                    title ?? error.line,
                    message: message,
                    isPresented: $isPresented,
                    buttons: [IosAlertButton(String(localized: "OK"), preferred: true)]
                ) {
                    details
                }
            }
        }
        .countsLayout(countsBody)
    }

    /// The error's line, under a title that isn't that line.
    private var message: String? {
        title == nil ? nil : error.line
    }

    @ViewBuilder
    private var details: some View {
        if let detail = error.detail {
            IosErrorDetails(detail)
        }
    }
}

extension View {
    /// Show `error` in a `FailureAlert` over the whole screen while it is
    /// set; closing the alert clears it.
    public func failureAlert(_ error: Binding<DisplayError?>) -> some View {
        overlay {
            if let shown = error.wrappedValue {
                FailureAlert(
                    shown,
                    isPresented: Binding(
                        get: { error.wrappedValue != nil },
                        set: { if !$0 { error.wrappedValue = nil } }
                    )
                )
            }
        }
    }
}
