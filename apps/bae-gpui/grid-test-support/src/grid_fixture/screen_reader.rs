//! What a screen reader reads of the fixture's window, and the control its keyboard is on.

use gpui::AccessibleAction;

use super::GridFixture;

impl GridFixture {
    /// Ask the control `id` for `action` as a screen reader does, which has been on since before
    /// the window's last draw.
    pub(crate) fn screen_reader_asks(&mut self, id: &'static str, action: AccessibleAction) {
        let node = self.window.node_of_element(&gpui::ElementId::from(id));
        self.window.screen_reader_asks(action, &node);
        self.settle();
    }

    /// The names of the cards the window shows as picked, which a screen
    /// reader reads.
    pub(crate) fn cards_shown_picked(&mut self) -> Vec<String> {
        self.cards_shown("selected", "/aria/label")
    }

    /// Check that the window shows the cards `ids` as open and no other,
    /// which a screen reader reads.
    pub(crate) fn assert_shows_open(&mut self, ids: &[&'static str]) {
        self.window.activate_accessibility();
        self.settle();
        self.assert_drew_open(ids);
    }

    /// [`Self::assert_shows_open`] of what the window drew last, handing on none of the answers
    /// the fake owes. A screen reader has to be on since before that draw.
    pub(crate) fn assert_drew_open(&mut self, ids: &[&'static str]) {
        let open = self.cards_flagged("expanded", "/element_id");
        let wanted: Vec<_> =
            ids.iter().map(|id| format!("{:?}", gpui::ElementId::from(*id))).collect();
        assert_eq!(open, wanted);
    }

    /// Whether a screen reader skips the control `id`, which is inside a node
    /// it skips, as a closing detail's view is.
    pub(crate) fn screen_reader_skips(&mut self, id: &'static str) -> bool {
        self.window.activate_accessibility();
        self.app.cx.run_until_parked();
        let tree = self.window.tree();
        let nodes = tree["nodes"].as_object().expect("GPUI reports nodes");
        let element = format!("{:?}", gpui::ElementId::from(id));
        let (mut node, _) = nodes
            .iter()
            .find(|(_, node)| node["element_id"] == element.as_str())
            .unwrap_or_else(|| panic!("no node {id}: {tree}"));
        while let Some((parent, above)) = nodes.iter().find(|(_, above)| {
            above["children"]
                .as_array()
                .is_some_and(|children| children.iter().any(|child| child.as_str() == Some(node)))
        }) {
            let named = above["element_id"].as_str();
            if named.is_some_and(|named| named.contains("album-detail-content-")) {
                return true;
            }
            node = parent;
        }
        false
    }

    /// The role and name of each node a screen reader reads inside the card
    /// `id`, in the order it reads them.
    pub(crate) fn card_reads(&mut self, id: &'static str) -> Vec<(String, String)> {
        self.window.activate_accessibility();
        self.settle();
        let tree = self.window.tree();
        let nodes = tree["nodes"].as_object().expect("GPUI reports nodes");
        let element = format!("{:?}", gpui::ElementId::from(id));
        let card = nodes
            .values()
            .find(|node| node["element_id"] == element.as_str())
            .unwrap_or_else(|| panic!("no card {id}: {tree}"));
        card["children"]
            .as_array()
            .expect("a card has children")
            .iter()
            .map(|child| {
                let aria = &nodes[child.as_str().expect("a child is a node's ID")]["aria"];
                let text = |name: &str| {
                    let text = aria[name].as_str();
                    text.unwrap_or_else(|| panic!("a node of {id} has no {name}: {tree}"))
                        .to_owned()
                };
                (text("role"), text("label"))
            })
            .collect()
    }

    /// The controls and texts among `ids` in the order a screen reader reads
    /// them. A control is named by its element id, and a text by its words.
    pub(crate) fn read_order(&mut self, ids: &[&'static str]) -> Vec<&'static str> {
        self.window.activate_accessibility();
        self.settle();
        let elements: Vec<_> =
            ids.iter().map(|id| (format!("{:?}", gpui::ElementId::from(*id)), *id)).collect();
        let read = self.window.read_in_order().into_iter();
        read.filter_map(|node| {
            elements.iter().find(|(element, id)| {
                node["element_id"] == element.as_str() || node["aria"]["value"] == *id
            })
        })
        .map(|(_, id)| *id)
        .collect()
    }

    /// Move the keyboard to the next control, as Tab does, and give which of `ids` has it.
    pub(crate) fn focus_next(&mut self, ids: &[&'static str]) -> &'static str {
        self.window.activate_accessibility();
        self.window.visual.update(|window, cx| window.focus_next(cx));
        self.settle();
        self.focused(ids)
    }

    /// Which of `ids` has the keyboard. A screen reader has to be on since before the window's
    /// last draw.
    pub(crate) fn focused(&mut self, ids: &[&'static str]) -> &'static str {
        let node = self.window.focused_node();
        let element = &node["element_id"];
        let has = |id: &&'static str| element == &format!("{:?}", gpui::ElementId::from(*id));
        ids.iter().copied().find(has).unwrap_or_else(|| panic!("none of {ids:?}: {node}"))
    }

    /// The text at the JSON pointer `text` of each node the accessibility
    /// tree marks `flag`, sorted.
    fn cards_shown(&mut self, flag: &str, text: &str) -> Vec<String> {
        self.window.activate_accessibility();
        self.settle();
        self.cards_flagged(flag, text)
    }

    /// [`Self::cards_shown`] in the window's last draw.
    fn cards_flagged(&mut self, flag: &str, text: &str) -> Vec<String> {
        let tree = self.window.tree();
        let mut texts: Vec<_> = tree["nodes"]
            .as_object()
            .expect("GPUI reports nodes")
            .values()
            .filter(|node| node["aria"][flag] == true)
            .map(|node| {
                let shown = node.pointer(text).and_then(|shown| shown.as_str());
                shown.expect("a card has a name and an ID").to_owned()
            })
            .collect();
        texts.sort();
        texts
    }
}
