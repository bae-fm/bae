package fm.bae.app.core

import fm.bae.app.HANG_GUARD_MS
import fm.bae.app.TEST_ACCESS_KEY
import fm.bae.app.TEST_SECRET_KEY
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.withTimeout
import uniffi.bae_bridge_settings.BridgeInviteAccess
import uniffi.bae_bridge_settings.BridgeInviteLifetime
import uniffi.bae_bridge_settings.BridgeInviteProgress
import uniffi.bae_bridge_settings.BridgeInviteShown
import uniffi.bae_bridge_settings.BridgeJoinRequest
import uniffi.bae_bridge_settings.BridgeMemberRole
import uniffi.bae_bridge_settings.BridgeSettingsInterface
import uniffi.bae_bridge_sync.BridgeSyncInterface

/** Run [wait], which ends on core's answer, and fail it when no answer comes within the hang guard. */
internal fun <T> waiting(wait: suspend () -> T): T = runBlocking { withTimeout(HANG_GUARD_MS) { wait() } }

/**
 * The code of an invite to the library of [settings] for a person who joins in [role] and reaches its storage through
 * [access]: by default with the test libraries' S3 key, which the code carries.
 */
internal fun inviteCodeOf(
    settings: BridgeSettingsInterface,
    role: BridgeMemberRole,
    access: BridgeInviteAccess = BridgeInviteAccess.S3AccessKey(TEST_ACCESS_KEY, TEST_SECRET_KEY),
): String =
    waiting {
        val invite = settings.inviteMember(role, access, BridgeInviteLifetime.SEVEN_DAYS)
        val reads = settings.subscribeInvite(invite)
        try {
            var code: String? = null
            while (code == null) {
                code = (reads.next()?.shown as? BridgeInviteShown.Code)?.code
            }
            code
        } finally {
            reads.cancel()
        }
    }

/**
 * Give [answer] the join request a new device has sent for an invite of the library of [settings], whose [sync] is the
 * same library's.
 */
internal fun answerJoinRequest(
    settings: BridgeSettingsInterface,
    sync: BridgeSyncInterface,
    answer: suspend (BridgeJoinRequest) -> Unit,
) = waiting {
    // The request is in storage; sync now, so this device sees it without waiting out its sync interval.
    val reads = settings.subscribeWaitingJoinRequest(emptyList())
    sync.triggerSync()
    try {
        while (true) {
            val shown = reads.next()?.shown
            val progress = (shown as? BridgeInviteShown.Code)?.progress
            if (progress is BridgeInviteProgress.Deciding) {
                answer(progress.request)
                return@waiting
            }
        }
    } finally {
        reads.cancel()
    }
}
