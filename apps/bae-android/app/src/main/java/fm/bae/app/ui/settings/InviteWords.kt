package fm.bae.app.ui.settings

import android.content.Context
import android.text.format.DateUtils
import fm.bae.app.R
import fm.bae.app.coreString
import fm.bae.app.factsLine
import uniffi.bae_bridge_settings.BridgeInvite
import uniffi.bae_bridge_settings.BridgeMemberRole

// The words of an invite that names nobody, as each invite does in a library that a computer keeps.

/** The invite by the role it gives ("Member invite"). An invite for a member's new keys gives no role. */
fun BridgeInvite.roleLine(context: Context): String =
    when (role) {
        BridgeMemberRole.MEMBER -> context.getString(R.string.invite_open_member)
        BridgeMemberRole.ADMIN -> context.getString(R.string.invite_open_admin)
        null -> context.coreString("core.invite.open")
    }

/** When the person made the invite and when it ends: "Made Dec 31, 2:14 PM · Ends Jan 7". */
fun BridgeInvite.lifetimeLine(context: Context): String {
    val made = DateUtils.formatDateTime(context, madeAt.toEpochMilli(), DAY or DateUtils.FORMAT_SHOW_TIME)
    return context.factsLine(
        listOf(context.getString(R.string.invite_made, made), context.getString(R.string.invite_ends, endDay(context))),
    )
}

/** What the question before a cancel says: "The member invite that ends Jan 7 will stop working." */
fun BridgeInvite.cancelLine(context: Context): String =
    when (role) {
        BridgeMemberRole.MEMBER -> context.getString(R.string.invite_cancel_member, endDay(context))
        BridgeMemberRole.ADMIN -> context.getString(R.string.invite_cancel_admin, endDay(context))
        null -> context.coreString("core.invite.cancel_confirm.nobody")
    }

private fun BridgeInvite.endDay(context: Context): String =
    DateUtils.formatDateTime(context, endsAt.toEpochMilli(), DAY)

/** A day by its month's short name, with no year: an invite lasts 30 days at most. */
private const val DAY = DateUtils.FORMAT_SHOW_DATE or DateUtils.FORMAT_ABBREV_MONTH or DateUtils.FORMAT_NO_YEAR
