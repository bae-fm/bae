use bae_gpui_bae_kit::theme::GpuiTheme;
use bae_gpui_bae_kit_views::{
    control::Control, pop_up_entries, GpuiPopUpButton, PopUpChoose, PopUpEntry, PopUpOption,
    Presentations,
};
use gpui::{AnyElement, Entity, IntoElement, SharedString};

/// A settings row's pop-up of one setting's `choices`, which hands the picked
/// one to `choose`. Its menu opens over `presentations`.
pub(crate) fn row_pop_up<V: Copy + PartialEq + 'static>(
    control: Control,
    choices: Vec<(V, SharedString)>,
    selected: V,
    choose: PopUpChoose<V>,
    presentations: Entity<Presentations>,
    theme: GpuiTheme,
) -> AnyElement {
    let value = choices
        .iter()
        .find(|(choice, _)| *choice == selected)
        .map(|(_, title)| title.clone())
        .expect("the pop-up lists the selected choice");
    GpuiPopUpButton {
        control,
        value,
        entries: std::rc::Rc::new(move |_| {
            let entries = choices
                .iter()
                .map(|(value, title)| {
                    PopUpEntry::Option(PopUpOption {
                        title: title.clone(),
                        value: *value,
                        detail: None,
                    })
                })
                .collect();
            pop_up_entries(entries, &selected, choose.clone())
        }),
        native: false,
        width: None,
        stack: presentations,
        theme,
    }
    .into_any_element()
}
