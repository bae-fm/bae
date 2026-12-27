use std::{cell::RefCell, rc::Rc};

use accesskit_consumer::{Node, TextPosition, Tree};
use bae_gpui_bae_kit_views::shot_elements::{Paint, Role, Semantics, ShotPaint};
use gpui::{
    accesskit::{ActionData, ActionRequest, NodeId, TextSelection, TreeId},
    px, AccessibleAction, AnyWindowHandle, App, Background, Bounds, KeyDownEvent, KeyUpEvent,
    Keystroke, Modifiers, MouseButton, Pixels, Point, ScrollDelta, ScrollEvent, Size,
    TestAppContext, VisualTestContext, Window,
};
use serde_json::Value;

use crate::click;

pub struct HarnessWindow {
    pub visual: VisualTestContext,
}

impl HarnessWindow {
    pub fn new(window: AnyWindowHandle, cx: &TestAppContext) -> Self {
        Self { visual: VisualTestContext::from_window(window, cx) }
    }

    pub fn click(&mut self, id: &'static str) {
        // The recorded ID names both the debug bounds and the accessibility node.
        let bounds = self.visual.debug_bounds(id);
        let center = bounds.unwrap_or_else(|| panic!("The window has no control {id}")).center();
        self.visual.simulate_click(center, Modifiers::none());
    }

    /// Clicks the control `id` twice with no draw between, as two presses of a control that the
    /// window has not drawn again since the first.
    pub fn click_twice_before_a_redraw(&mut self, id: &'static str) {
        let bounds = self.visual.debug_bounds(id);
        let center = bounds.unwrap_or_else(|| panic!("The window has no control {id}")).center();
        self.visual.update(|window, cx| {
            for _ in 0..2 {
                click(center, MouseButton::Left, Modifiers::none(), 1, window, cx);
            }
        });
    }

    pub fn type_text(&mut self, text: &str) {
        self.visual.simulate_input(text);
    }

    pub fn shortcut(&mut self, keys: &str) {
        self.visual.simulate_keystrokes(keys);
    }

    /// Press and release Space, which is what presses a focused button.
    pub fn press_space(&mut self) {
        let keystroke = Keystroke::parse("space").expect("Space is a keystroke");
        self.visual.simulate_event(KeyDownEvent {
            keystroke: keystroke.clone(),
            is_held: false,
            prefer_character_input: false,
        });
        self.visual.simulate_event(KeyUpEvent { keystroke });
    }

    pub fn wheel(&mut self, position: Point<Pixels>, lines: Point<f32>) {
        self.visual.simulate_event(ScrollEvent {
            position,
            delta: ScrollDelta::Lines(lines),
            ..Default::default()
        });
    }

    pub fn resize(&mut self, size: Size<Pixels>) {
        self.visual.simulate_resize(size);
    }

    pub fn scale(&mut self, scale: f32) {
        self.visual.simulate_scale_factor_change(scale);
    }

    pub fn activate_accessibility(&mut self) {
        self.visual.simulate_accessibility_activation();
    }

    pub fn tree(&mut self) -> Value {
        let json = self.visual.update(|window, _| {
            assert!(window.is_a11y_active());
            window.debug_a11y_tree_json().expect("the active window has an accessibility tree")
        });
        serde_json::from_str(&json).expect("GPUI reports valid accessibility JSON")
    }

    /// The names of the lines the open menus offer, from the top. The window's accessibility
    /// tree is active.
    pub fn menu_lines(&mut self) -> Vec<String> {
        line_names(&self.read_in_order())
    }

    /// The names of the lines that the menu `menu` offers, from the top, in a window whose menu
    /// bar has items of its own. The window's accessibility tree is active.
    pub fn menu_lines_below(&mut self, menu: &Value) -> Vec<String> {
        line_names(&self.read_below(menu))
    }

    /// The node with the keyboard, while an element has it. The window's accessibility tree is
    /// active.
    pub fn node_with_keys(&mut self) -> Option<Value> {
        let mut tree = self.tree();
        let focused = tree["gpui_focus"].as_str()?.to_owned();
        Some(tree["nodes"][focused].take())
    }

    /// The accessibility tree as the Windows and Linux adapters read it. The window's
    /// accessibility tree is active.
    pub fn reader_tree(&mut self) -> Tree {
        let update = self.visual.last_accessibility_tree();
        let update = update.expect("the active window has an accessibility tree");
        Tree::new(update, true)
    }

    /// The node with the keyboard. The window's accessibility tree is active.
    pub fn focused_node(&mut self) -> Value {
        self.node_with_keys().expect("an element has the keyboard")
    }

    /// The `aria` of the node with the keyboard. The window's accessibility tree is active.
    pub fn focused_aria(&mut self) -> Value {
        self.focused_node()["aria"].take()
    }

    /// Each node of the accessibility tree below its root, in the order a
    /// screen reader reads them.
    pub fn read_in_order(&mut self) -> Vec<Value> {
        let tree = self.tree();
        let root = tree["root"].as_str().expect("the tree has a root");
        nodes_below(&tree, &tree["nodes"][root])
    }

    /// Each node of the accessibility tree below `node`, in the order a screen reader
    /// reads them.
    pub fn read_below(&mut self, node: &Value) -> Vec<Value> {
        nodes_below(&self.tree(), node)
    }

    /// The `aria` of each node a screen reader reads, in order.
    pub fn read_aria(&mut self) -> Vec<Value> {
        self.read_in_order().into_iter().map(|mut node| node["aria"].take()).collect()
    }

    /// What the window's alert says, while one is open. The window's accessibility tree is
    /// active.
    pub fn alert_message(&mut self) -> Option<String> {
        let tree = self.tree();
        let nodes = tree["nodes"].as_object().expect("GPUI reports nodes");
        let mut alerts = nodes.values().filter(|node| node["aria"]["role"] == "AlertDialog");
        let message = alerts.next().map(|node| {
            node["aria"]["description"].as_str().expect("an alert has a message").to_owned()
        });
        assert!(alerts.next().is_none(), "The window shows more than one alert: {tree}");
        message
    }

    pub fn click_accessible(&mut self, role: &str, label: &str, id: &'static str) {
        let node = self.accessible_node(role, label);
        let element = node["element_id"].as_str().expect("The control has a stable ID");
        assert_eq!(element, format!("{:?}", gpui::ElementId::from(id)));
        self.click(id);
    }

    /// Asks the one control with `role` and `label` for a click as a screen reader
    /// does, which sends the window no mouse event.
    pub fn screen_reader_click(&mut self, role: &str, label: &str) {
        self.screen_reader_action(role, label, AccessibleAction::Click, None);
    }

    /// Asks the one control with `role` and `label` for `action` with `data`, as a screen
    /// reader does.
    pub fn screen_reader_action(
        &mut self,
        role: &str,
        label: &str,
        action: AccessibleAction,
        data: Option<ActionData>,
    ) {
        let request = self.action_request(role, label, action, data);
        self.visual.simulate_accessibility_action(request);
    }

    /// The request that a screen reader's adapter makes of the one control with `role` and
    /// `label`.
    pub fn action_request(
        &mut self,
        role: &str,
        label: &str,
        action: AccessibleAction,
        data: Option<ActionData>,
    ) -> ActionRequest {
        let node = self.accessible_node(role, label);
        node_request(&node, action, data)
    }

    /// Asks the node `node` of the tree for `action` as a screen reader does.
    pub fn screen_reader_asks(&mut self, action: AccessibleAction, node: &Value) {
        self.visual.simulate_accessibility_action(node_request(node, action, None));
    }

    /// The accessibility node of the one element `id`, in the tree as it is now.
    pub fn node_of_element(&mut self, id: &gpui::ElementId) -> Value {
        let element = format!("{id:?}");
        self.one_node(&element, |node| node["element_id"] == element)
    }

    /// The accessibility node of the one control with `role` and `label`, in the
    /// tree as it is now.
    pub fn accessible_node(&mut self, role: &str, label: &str) -> Value {
        self.one_node(&format!("{role} named {label}"), |node| {
            node["aria"]["role"] == role && node["aria"]["label"] == label
        })
    }

    /// The one node of the tree as it is now that `matches`, which a failure names `named`.
    fn one_node(&mut self, named: &str, matches: impl Fn(&Value) -> bool) -> Value {
        let tree = self.tree();
        let nodes = tree["nodes"].as_object().expect("GPUI reports nodes");
        let mut matching = nodes.values().filter(|node| matches(node));
        let node = matching.next().unwrap_or_else(|| panic!("The window has no {named}: {tree}"));
        assert!(matching.next().is_none(), "The window has more than one {named}: {tree}");
        node.clone()
    }

    /// Each text the window paints and where it paints it, in paint order, as a
    /// shot records them.
    pub fn painted_texts(&mut self) -> Vec<(String, Bounds<Pixels>)> {
        let texts = self.painted_elements().into_iter().filter(|(role, ..)| *role == Role::Text);
        texts.map(|(_, text, bounds)| (text, bounds)).collect()
    }

    /// The texts the window paints that start with `prefix`, each with its top,
    /// top to bottom.
    pub fn placed_texts(&mut self, prefix: &str) -> Vec<(String, Pixels)> {
        let mut texts: Vec<_> = self
            .painted_texts()
            .into_iter()
            .filter(|(text, _)| text.starts_with(prefix))
            .map(|(text, bounds)| (text, bounds.top()))
            .collect();
        texts.sort_by(|a, b| a.1.partial_cmp(&b.1).expect("tops are numbers"));
        texts
    }

    /// [`painted_elements`] of this window.
    pub fn painted_elements(&mut self) -> Vec<(Role, String, Bounds<Pixels>)> {
        self.visual.update(painted_elements)
    }

    /// What each element the window paints says of itself, and its box, in paint order, as a
    /// shot records them.
    pub fn painted_semantics(&mut self) -> Vec<(Semantics, Bounds<Pixels>)> {
        self.visual.update(painted_semantics)
    }

    /// The words the window paints, in the order it paints them.
    pub fn painted_words(&mut self) -> Vec<String> {
        self.painted_texts().into_iter().map(|(words, _)| words).collect()
    }

    /// Each picture the window's last frame paints: the box it paints over, how many
    /// pixels across its image is, and how opaque it paints.
    pub fn painted_pictures(&mut self) -> Vec<(Bounds<Pixels>, i32, f32)> {
        self.visual.update(|window, _| {
            let scale = window.scale_factor();
            let pictures = window.painted_pictures().into_iter();
            let painted = pictures.map(|picture| {
                let bounds = picture.bounds.map(|length| px(length.as_f32() / scale));
                (bounds, picture.tile.bounds.size.width.0, picture.opacity)
            });
            painted.collect()
        })
    }

    /// Whether the window paints a quad with `fill` at `target`, an element's bounds.
    pub fn paints_fill(&mut self, target: Bounds<Pixels>, fill: Background) -> bool {
        self.visual.update(|window, _| {
            let target = target.scale(window.scale_factor());
            let quads = window.painted_quads();
            quads.iter().any(|quad| quad.bounds == target && quad.background == fill)
        })
    }

    pub fn set_viewport(&mut self) {
        self.resize(gpui::size(px(800.), px(600.)));
        self.scale(1.);
    }
}

/// Each node of `tree`, the text runs of its fields too.
pub fn reader_nodes(tree: &Tree) -> Vec<Node<'_>> {
    let mut nodes = vec![tree.state().root()];
    let mut next = 0;
    while let Some(node) = nodes.get(next).copied() {
        nodes.extend(node.children());
        next += 1;
    }
    nodes
}

/// The one text input that a screen reader names `label`.
pub fn reader_field<'tree>(tree: &'tree Tree, label: &str) -> Node<'tree> {
    let named = |node: &Node| node.is_text_input() && node.label().as_deref() == Some(label);
    let mut fields = reader_nodes(tree).into_iter().filter(named);
    let field = fields.next().unwrap_or_else(|| panic!("The window has no field named {label}"));
    assert!(fields.next().is_none(), "More than one field is named {label}");
    field
}

/// The selection from the character `anchor` to the character `focus` of the field that a
/// screen reader names `label`, counted in its whole text, as an adapter states it.
pub fn reader_selection(tree: &Tree, label: &str, anchor: usize, focus: usize) -> TextSelection {
    let field = reader_field(tree, label);
    let position = |index| {
        let position = field.text_position_from_global_usv_index(index);
        position.expect("a place in the text").to_degenerate_range().to_text_selection().anchor
    };
    TextSelection { anchor: position(anchor), focus: position(focus) }
}

/// What a screen reader reads between two positions of one field.
pub fn reader_text(from: TextPosition<'_>, to: TextPosition<'_>) -> String {
    let mut range = from.to_degenerate_range();
    range.set_end(to);
    range.text()
}

/// Each labelled element `window` paints, with its role, label and box, as a
/// shot records them.
pub fn painted_elements(window: &mut Window, cx: &mut App) -> Vec<(Role, String, Bounds<Pixels>)> {
    let labelled =
        |(semantics, bounds): (Semantics, _)| Some((semantics.role, semantics.label?, bounds));
    painted_semantics(window, cx).into_iter().filter_map(labelled).collect()
}

fn painted_semantics(window: &mut Window, cx: &mut App) -> Vec<(Semantics, Bounds<Pixels>)> {
    let painted = Rc::new(RefCell::new(Vec::new()));
    let found = painted.clone();
    cx.set_global(ShotPaint::new(move |paint| {
        if let Paint::Element(element) = paint {
            found.borrow_mut().push((element.semantics, element.bounds));
        }
        None
    }));
    window.refresh();
    window.draw(cx).clear(cx);
    cx.remove_global::<ShotPaint>();
    painted.take()
}

/// The request for `action` with `data` that a screen reader's adapter makes of the node
/// `node` of the tree.
fn node_request(node: &Value, action: AccessibleAction, data: Option<ActionData>) -> ActionRequest {
    let id = node["accesskit_id"].as_str().expect("GPUI reports each node's ID");
    ActionRequest {
        action,
        target_tree: TreeId::ROOT,
        target_node: NodeId(id.parse().expect("a node's ID is a number")),
        data,
    }
}

/// The name of each menu item among `nodes`, in their order.
fn line_names(nodes: &[Value]) -> Vec<String> {
    let lines = nodes.iter().filter(|node| {
        node["aria"]["role"].as_str().is_some_and(|role| role.starts_with("MenuItem"))
    });
    lines.map(|node| node["aria"]["label"].as_str().expect("a line has a name").into()).collect()
}

/// Each node of `tree` below `node`, each node before its own children. A text run is a part
/// of its field's text, which a screen reader reads by range, and is not one of them.
fn nodes_below(tree: &Value, node: &Value) -> Vec<Value> {
    let mut nodes = Vec::new();
    for child in node["children"].as_array().into_iter().flatten() {
        let child = &tree["nodes"][child.as_str().expect("a child has an id")];
        if child["aria"]["role"] == "TextRun" {
            continue;
        }
        nodes.push(child.clone());
        nodes.extend(nodes_below(tree, child));
    }
    nodes
}
