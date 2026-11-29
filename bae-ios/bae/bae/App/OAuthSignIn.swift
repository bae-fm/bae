#if BAE_OAUTH_PROVIDERS
import AuthenticationServices
import BaeKit
import Foundation
import UIKit
import os.log

private let logger = Logger.bae("OAuthSignIn")

enum OAuthSignInError: Error, LocalizedError {
    case unreadableConfig(String)
    case malformedConfig(String)
    case missingRedirect(String)

    var errorDescription: String? {
        switch self {
        case .unreadableConfig(let message):
            String(localized: "Could not read oauth-creds.json: \(message)")
        case .malformedConfig(let message):
            String(localized: "oauth-creds.json is malformed: \(message)")
        case .missingRedirect(let provider):
            String(localized: "oauth-creds.json is missing redirect_uri for \(provider).")
        }
    }
}

/// This build's OAuth applications for Dropbox and OneDrive and the sign-in
/// coven presents when a provider needs the person to sign in, loaded from a
/// gitignored `oauth-creds.json` in the app bundle: bae and coven ship no
/// credentials. The file has one entry per provider, `dropbox` and
/// `onedrive`, each with the `redirect_uri` registered for this app (a
/// custom scheme) and, for a provider this build offers, its `client_id`. A
/// provider without a client id isn't registered, and coven says so when it
/// is asked for; without the file, provider sign-in is unavailable.
///
/// File shape:
/// ```json
/// {
///   "dropbox": { "client_id": "<app-key>", "redirect_uri": "<scheme>:/oauth" },
///   "onedrive": { "client_id": "<client-id>", "redirect_uri": "<scheme>:/oauth" }
/// }
/// ```
struct OAuthSignIn {
    let clients: BridgeOAuthClients
    let redirects: BridgeOAuthRedirects

    /// Load the bundled config, or nil when none is bundled.
    static func load() throws -> OAuthSignIn? {
        guard
            let url = Bundle.main.url(
                forResource: "oauth-creds",
                withExtension: "json"
            )
        else {
            logger.debug(
                "oauth-creds.json not bundled; provider sign-in unavailable"
            )
            return nil
        }
        let data: Data
        do {
            data = try Data(contentsOf: url)
        }
        catch {
            throw OAuthSignInError.unreadableConfig(error.localizedDescription)
        }
        return try parse(data)
    }

    /// Decode the raw `oauth-creds.json` bytes.
    static func parse(_ data: Data) throws -> OAuthSignIn {
        let decoded: Any
        do {
            decoded = try JSONSerialization.jsonObject(with: data)
        }
        catch {
            throw OAuthSignInError.malformedConfig(error.localizedDescription)
        }
        guard let raw = decoded as? [String: [String: String]] else {
            throw OAuthSignInError.malformedConfig(
                "Expected a JSON object whose values are provider credential objects."
            )
        }
        func redirect(_ provider: String) throws -> String {
            guard let uri = raw[provider]?["redirect_uri"], !uri.isEmpty else {
                throw OAuthSignInError.missingRedirect(provider)
            }
            return uri
        }
        func clientId(_ provider: String) -> String? {
            raw[provider]?["client_id"].flatMap { $0.isEmpty ? nil : $0 }
        }
        return OAuthSignIn(
            clients: BridgeOAuthClients(
                dropboxAppKey: clientId("dropbox"),
                onedriveClientId: clientId("onedrive")
            ),
            redirects: BridgeOAuthRedirects(
                dropbox: try redirect("dropbox"),
                onedrive: try redirect("onedrive")
            )
        )
    }

    /// Register the applications and the sign-in with the host, once at
    /// launch, before any restore, join or sign-in runs.
    func register(host: BridgeHost) {
        host.setOauthClients(clients: clients)
        host.setOauthPresenter(redirects: redirects, callback: WebSignIn())
    }
}

/// The sign-in coven presents: the provider's page in
/// `ASWebAuthenticationSession`, which returns the redirect the provider
/// sends back to the app's scheme. Closing the page cancels the sign-in, and
/// coven cancelling it closes the page.
private final class WebSignIn: OAuthPresenterCallback {
    func present(authorizationUrl: String) async throws -> String {
        guard let url = URL(string: authorizationUrl),
            let scheme = Self.redirectScheme(of: url)
        else {
            throw BridgeOAuthPresentationError.Failed(
                detail: "the sign-in address names no redirect: \(authorizationUrl)"
            )
        }
        return
            try await MainActor.run {
                guard let window = Self.keyWindow() else {
                    logger.error("No window is key to show the sign-in page over")
                    throw BridgeOAuthPresentationError.Failed(
                        detail: "no window is key to show the sign-in page over"
                    )
                }
                return WebSignInSession(url: url, scheme: scheme, window: window)
            }
            .run()
    }

    /// The app's key window, which the sign-in page shows over.
    @MainActor
    private static func keyWindow() -> UIWindow? {
        UIApplication.shared.connectedScenes
            .compactMap { $0 as? UIWindowScene }
            .flatMap(\.windows)
            .first { $0.isKeyWindow }
    }

    /// The scheme of the redirect the authorization address asks the
    /// provider to send back to, which the session waits for.
    private static func redirectScheme(of url: URL) -> String? {
        let redirect = URLComponents(url: url, resolvingAgainstBaseURL: false)?
            .queryItems?
            .first { $0.name == "redirect_uri" }?
            .value
        return redirect.flatMap { URL(string: $0)?.scheme }
    }
}

/// One sign-in page, over the app's window.
@MainActor
private final class WebSignInSession: NSObject,
    ASWebAuthenticationPresentationContextProviding
{
    private let url: URL
    private let scheme: String
    /// The window the page shows over.
    private let window: UIWindow
    private var session: ASWebAuthenticationSession?

    init(url: URL, scheme: String, window: UIWindow) {
        self.url = url
        self.scheme = scheme
        self.window = window
    }

    func run() async throws -> String {
        try await withTaskCancellationHandler {
            try await withCheckedThrowingContinuation { finished in
                let session = ASWebAuthenticationSession(
                    url: url,
                    callback: .customScheme(scheme)
                ) { redirect, error in
                    if let redirect {
                        finished.resume(returning: redirect.absoluteString)
                    }
                    else if let error = error as? ASWebAuthenticationSessionError,
                        error.code == .canceledLogin
                    {
                        finished.resume(throwing: BridgeOAuthPresentationError.Cancelled)
                    }
                    else {
                        logger.error(
                            "The sign-in page failed: \(String(reflecting: error))"
                        )
                        finished.resume(
                            throwing: BridgeOAuthPresentationError.Failed(
                                detail: String(describing: error)
                            )
                        )
                    }
                }
                session.presentationContextProvider = self
                self.session = session
                guard session.start() else {
                    finished.resume(
                        throwing: BridgeOAuthPresentationError.Failed(
                            detail: "the sign-in page did not open"
                        )
                    )
                    return
                }
            }
        } onCancel: {
            Task { @MainActor in self.session?.cancel() }
        }
    }

    nonisolated func presentationAnchor(
        for _: ASWebAuthenticationSession
    ) -> ASPresentationAnchor {
        MainActor.assumeIsolated { window }
    }
}
#endif
