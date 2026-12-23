use gpui::{
    px, AnyWindowHandle, KeyDownEvent, KeyUpEvent, Keystroke, Modifiers, Pixels, Point,
    ScrollDelta, ScrollEvent, Size, TestAppContext, VisualTestContext,
};
use serde_json::Value;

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
        let tree = self.tree();
        let mut matching = tree["nodes"]
            .as_object()
            .expect("GPUI reports nodes")
            .values()
            .filter(|node| node["aria"]["role"] == role && node["aria"]["label"] == label);
        let node =
            matching.next().unwrap_or_else(|| panic!("The window has no {role} named {label}"));
        assert!(matching.next().is_none(), "The window has multiple {role} controls named {label}");
        let element = node["element_id"].as_str().expect("The control has a stable ID");
        assert_eq!(element, format!("{:?}", gpui::ElementId::from(id)));
        self.click(id);
    }

    pub fn set_viewport(&mut self) {
        self.resize(gpui::size(px(800.), px(600.)));
        self.scale(1.);
    }
}
