import BaeKit
import Foundation

/// Automation server settings and credentials, used by the Automation settings
/// tab. Token values are returned only for copy/rotate actions and are not kept
/// in observable state.
public final class Automation: Sendable, Observable {
    public let setMcpServerConfig:
        @Sendable (_ enabled: Bool, _ portText: String) async throws -> Void
    public let getMcpServerStatus:
        @Sendable () async throws -> BridgeServerStatus
    public let getMcpToken: @Sendable () async throws -> String
    public let generateMcpToken: @Sendable () async throws -> String
    public let setMcpToken: @Sendable (_ token: String) async throws -> Void

    public init(
        setMcpServerConfig:
            @escaping @Sendable (Bool, String) async throws -> Void,
        getMcpServerStatus:
            @escaping @Sendable () async throws ->
            BridgeServerStatus,
        getMcpToken: @escaping @Sendable () async throws -> String,
        generateMcpToken: @escaping @Sendable () async throws -> String,
        setMcpToken: @escaping @Sendable (String) async throws -> Void
    ) {
        self.setMcpServerConfig = setMcpServerConfig
        self.getMcpServerStatus = getMcpServerStatus
        self.getMcpToken = getMcpToken
        self.generateMcpToken = generateMcpToken
        self.setMcpToken = setMcpToken
    }

    public convenience init(handle: any AppHandleProtocol) {
        self.init(
            setMcpServerConfig: {
                guard let port = UInt16($1), port > 0 else {
                    throw AutomationValidationError.invalidPort
                }
                try await handle.settings()
                    .setMcpServerConfig(enabled: $0, port: port)
            },
            getMcpServerStatus: {
                try await handle.settings().getMcpServerStatus()
            },
            getMcpToken: { try await handle.settings().getMcpToken() },
            generateMcpToken: { handle.settings().generateMcpToken() },
            setMcpToken: { try await handle.settings().setMcpToken(token: $0) }
        )
    }
}

private enum AutomationValidationError: LocalizedError {
    case invalidPort

    var errorDescription: String? {
        switch self {
        case .invalidPort:
            String(localized: "Enter a port from 1 to 65535.")
        }
    }
}
