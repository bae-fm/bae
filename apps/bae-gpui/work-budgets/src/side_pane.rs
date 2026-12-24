//! Work limits for the side pane and its history.

use crate::WorkBudget;

/// A press on History's choice of whose plays, which opens its menu.
pub fn history_press() -> WorkBudget {
    WorkBudget::discrete("history_press").allow_draws(2, "GPUI draws the press and the release")
}

/// A Ctrl-click that picks a play, which then shows as picked.
pub fn history_pick() -> WorkBudget {
    WorkBudget::discrete("history_pick")
        .allow_draws(3, "GPUI draws the press, the release and the picked row")
}

/// A press on a person in History's choice, whose menu closes over the rows.
pub fn history_choice() -> WorkBudget {
    WorkBudget::discrete("history_choice").allow_draws(
        5,
        "GPUI draws the press, the release, the row the closed menu leaves under the pointer, \
         the new count and the new plays",
    )
}

/// The plays of the last person chosen arriving under History's page.
pub fn history_chosen_answers() -> WorkBudget {
    WorkBudget::discrete("history_chosen_answers").allow_draws(
        3,
        "GPUI draws the new count, the new plays and the row that appears under the pointer",
    )
}

/// The device moving to another time zone under History's page.
pub fn history_zone() -> WorkBudget {
    WorkBudget::discrete("history_zone")
        .allow_draws(1, "The page words its headings and its rows' times again")
}

/// A press on History's Retry, whose plays appear where the button was.
pub fn history_retry() -> WorkBudget {
    WorkBudget::discrete("history_retry").allow_draws(
        5,
        "GPUI draws the press, the release, the count, the plays and the row that appears \
         under the pointer",
    )
}

/// A right press on a play, whose menu opens over the rows.
pub fn history_menu_open() -> WorkBudget {
    WorkBudget::discrete("history_menu_open").allow_draws(
        3,
        "GPUI draws the press, the release and the row that the menu takes the hover from",
    )
}

/// A press on a line of a play's menu, or of History's choice while the new plays have not
/// arrived, which closes over the rows.
pub fn history_menu_line() -> WorkBudget {
    WorkBudget::discrete("history_menu_line").allow_draws(
        3,
        "GPUI draws the press, the release and the row the closed menu leaves under the pointer",
    )
}

/// Two presses on a play, which open its album.
pub fn history_double_click() -> WorkBudget {
    WorkBudget::discrete("history_double_click")
        .allow_draws(4, "GPUI draws each of the two presses and releases")
}

/// A press on a tab of the side pane, whose content replaces the last tab's once core has given
/// its `answers`.
pub fn side_pane_tab(interaction: &'static str, answers: usize) -> WorkBudget {
    WorkBudget::discrete(interaction)
        .allow_draws(2 + answers, "GPUI draws the press, the release and each answer")
}

/// A press on the side pane's Close, which takes the pane off the window.
pub fn side_pane_close() -> WorkBudget {
    WorkBudget::discrete("side_pane_close")
        .allow_draws(3, "GPUI draws the press, the release and the window without the pane")
}

/// The window bar's *Queue* button putting the side pane on the window or taking it off, which
/// core answers with `answers` values that each show apart.
pub fn side_pane_queue_button(interaction: &'static str, answers: usize) -> WorkBudget {
    WorkBudget::discrete(interaction)
        .allow_draws(1 + answers, "GPUI draws the changed window and each of core's answers")
}

/// A press on the queue's card or its Play and Pause, which core answers with `answers` values.
pub fn side_pane_card_press(interaction: &'static str, answers: usize) -> WorkBudget {
    WorkBudget::discrete(interaction)
        .allow_draws(2 + answers, "GPUI draws the press, the release and each of core's answers")
}

/// Core's answers to reads whose tab the person has left.
pub fn side_pane_left_tab_answers() -> WorkBudget {
    WorkBudget::discrete("side_pane_left_tab_answers")
        .allow_draws(0, "Nothing on screen shows what a left tab read")
}

/// Core's answer that puts a heart on a queued track in the side pane.
pub fn side_pane_queue_heart() -> WorkBudget {
    WorkBudget::discrete("side_pane_queue_heart").allow_draws(1, "one draw for core's answer")
}

/// A play arriving in core's history while the side pane shows the queue.
pub fn side_pane_history_change() -> WorkBudget {
    WorkBudget::discrete("side_pane_history_change")
        .allow_draws(0, "The queue shows nothing of history")
}

/// Local midnight passing under History's page.
pub fn history_midnight() -> WorkBudget {
    WorkBudget::discrete("history_midnight").allow_draws(1, "The page words its day headings again")
}

/// A drag that shortens History's window by `draws` steps and changes of the rows in view.
pub fn resize_history(draws: usize) -> WorkBudget {
    WorkBudget::discrete("resize_history")
        .allow_draws(draws, "GPUI draws each size and each change of the rows in view")
}
