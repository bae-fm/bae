package fm.bae.app.ui.navigation

import androidx.compose.runtime.getValue
import androidx.compose.runtime.setValue

/** The pages of People and devices: the first, a person's, and this person's own devices. */
internal sealed interface PeoplePage {
    data object People : PeoplePage

    data class Person(
        val memberId: String,
    ) : PeoplePage

    data object Devices : PeoplePage
}

/** The dialog the person's menu asks the People and devices screen to open at once. */
internal enum class MembersOpening(
    /** The page that holds the dialog's button. */
    val page: PeoplePage,
) {
    /** The pairing of a new device, from Your devices. */
    ADD_DEVICE(PeoplePage.Devices),

    /** The invite of a person, from People. */
    INVITE(PeoplePage.People),
}
