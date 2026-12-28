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
    _subscriptions: Vec<Subscription>,
}

impl GpuiWindowTheme {
    pub fn observe(window: &mut Window, cx: &mut App) -> Entity<Self> {
        cx.new(|cx| {
            let system = cx.observe_window_appearance(window, Self::take_preferred);
            let preferences =
                cx.observe_global_in::<GpuiAppearancePreferences>(window, Self::take_preferred);
            Self { theme: Self::preferred(window, cx), _subscriptions: vec![system, preferences] }
        })
    }

    /// Follows the system appearance with the person's `choices` as given, for a window of a
    /// process that keeps no appearance preferences open.
    pub fn follow_system(
        choices: GpuiAppearance,
        window: &mut Window,
        cx: &mut App,
    ) -> Entity<Self> {
        cx.new(|cx| {
            let system =
                cx.observe_window_appearance(window, move |this: &mut Self, window, cx| {
                    this.take(GpuiTheme::resolve(choices, window.appearance()), cx);
                });
            Self {
                theme: GpuiTheme::resolve(choices, window.appearance()),
                _subscriptions: vec![system],
            }
        })
    }

    /// Uses a supplied appearance: a shot's or a test's, or that of a view made again when
    /// its theme changes.
    pub fn fixed(theme: GpuiTheme, cx: &mut App) -> Entity<Self> {
        cx.new(|_| Self { theme, _subscriptions: Vec::new() })
    }

    pub fn theme(&self) -> GpuiTheme {
        self.theme
    }

    /// The theme the appearance preferences give `window`.
    fn preferred(window: &Window, cx: &App) -> GpuiTheme {
        GpuiTheme::resolve(
            cx.global::<GpuiAppearancePreferences>().appearance(),
            window.appearance(),
        )
    }

    fn take_preferred(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.take(Self::preferred(window, cx), cx);
    }

    fn take(&mut self, theme: GpuiTheme, cx: &mut Context<Self>) {
        if self.theme != theme {
            self.theme = theme;
            cx.notify();
        }
    }
}
