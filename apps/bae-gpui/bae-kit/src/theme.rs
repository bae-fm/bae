//! Visual roles and the appearance each GPUI window draws in.

use gpui::{rgb, App, AppContext, Context, Entity, Rgba, Subscription, Window, WindowAppearance};

use crate::appearance_preferences::{GpuiAppearance, GpuiAppearancePreferences};

mod generated {
    include!(concat!(env!("CARGO_MANIFEST_DIR"), "/generated/theme.rs"));
}

pub use generated::{
    AccentChoice, AccentColors as GpuiThemeAccent, AppearanceColor, SurfaceTone,
    Theme as GpuiThemeColor, ThemeIcon as GpuiThemeIcon, ThemeOpacity, ThemeRadius, ThemeSize,
    ThemeSpace, ThemeText as GpuiThemeTextStyle, ToneSurfaces as GpuiThemeSurface,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct GpuiTheme {
    appearance: WindowAppearance,
    accent: AccentChoice,
    tone: SurfaceTone,
}

impl GpuiTheme {
    pub fn resolve(preferences: GpuiAppearance, system: WindowAppearance) -> Self {
        Self {
            appearance: preferences.mode.resolve(system),
            accent: preferences.accent,
            tone: preferences.tone,
        }
    }

    pub fn color(self, role: AppearanceColor) -> Rgba {
        role.resolve(self.appearance)
    }

    pub fn is_dark(self) -> bool {
        matches!(self.appearance, WindowAppearance::Dark | WindowAppearance::VibrantDark)
    }

    pub fn on_stage(self) -> Self {
        Self { appearance: WindowAppearance::Dark, ..self }
    }

    pub fn accent(self) -> Rgba {
        self.accent.colors().foreground(self.appearance)
    }

    pub fn text_selection(self) -> Rgba {
        // Match --bae-m-text-selection in the design system's shared controls.
        let base = match self.appearance {
            WindowAppearance::Dark | WindowAppearance::VibrantDark => rgb(0x5a5a5a),
            WindowAppearance::Light | WindowAppearance::VibrantLight => rgb(0xffffff),
        };
        base.blend(self.accent().opacity(0.298))
    }

    pub fn accent_colors(self) -> GpuiThemeAccent {
        self.accent.colors()
    }

    pub fn surfaces(self) -> GpuiThemeSurface {
        self.tone.surfaces(self.appearance)
    }
}

/// The observed theme for a window and its overlays.
pub struct GpuiWindowTheme {
    theme: GpuiTheme,
    _subscriptions: Option<[Subscription; 2]>,
}

impl GpuiWindowTheme {
    pub fn observe(window: &mut Window, cx: &mut App) -> Entity<Self> {
        cx.new(|cx| {
            let system = cx.observe_window_appearance(window, Self::update);
            let preferences =
                cx.observe_global_in::<GpuiAppearancePreferences>(window, Self::update);
            Self { theme: Self::resolve(window, cx), _subscriptions: Some([system, preferences]) }
        })
    }

    /// The theme of another window of the app whose window has this theme: it follows
    /// `window`'s appearance and the preferences, or keeps the supplied appearance.
    pub fn for_window(of: &Entity<Self>, window: &mut Window, cx: &mut App) -> Entity<Self> {
        let other = of.read(cx);
        if other._subscriptions.is_none() {
            let theme = other.theme;
            return Self::fixed(theme, cx);
        }
        Self::observe(window, cx)
    }

    /// Uses a supplied appearance for a shot or test.
    pub fn fixed(theme: GpuiTheme, cx: &mut App) -> Entity<Self> {
        cx.new(|_| Self { theme, _subscriptions: None })
    }

    pub fn theme(&self) -> GpuiTheme {
        self.theme
    }

    fn resolve(window: &Window, cx: &App) -> GpuiTheme {
        GpuiTheme::resolve(
            cx.global::<GpuiAppearancePreferences>().appearance(),
            window.appearance(),
        )
    }

    fn update(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let next = Self::resolve(window, cx);
        if self.theme != next {
            self.theme = next;
            cx.notify();
        }
    }
}
