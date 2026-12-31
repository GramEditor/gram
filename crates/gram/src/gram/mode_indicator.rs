use gpui::{Context, Element, Entity, Focusable, FontWeight, Render, Subscription, WeakEntity, Window, div};
use settings::Settings;
use terminal_view::TerminalView;
use ui::{Tooltip, text_for_keystrokes};
use vim::{Vim, VimEvent, VimGlobals};
use workspace::{
    StatusBarSettings, StatusItemView,
    item::{ItemHandle, TerminalEvent},
    ui::prelude::*,
};

/// The ModeIndicator displays the current mode in the status bar.
pub struct ModeIndicator {
    vim: Option<WeakEntity<Vim>>,
    terminal: Option<WeakEntity<TerminalView>>,
    pending_keys: Option<String>,
    vim_subscription: Option<Subscription>,
}

impl ModeIndicator {
    /// Construct a new mode indicator in this window.
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        cx.observe_pending_input(window, |this: &mut Self, window, cx| {
            this.update_pending_keys(window, cx);
            cx.notify();
        })
        .detach();

        let handle = cx.entity();
        let window_handle = window.window_handle();
        cx.observe_new::<Vim>(move |_, window, cx| {
            let Some(window) = window else {
                return;
            };
            if window.window_handle() != window_handle {
                return;
            }
            let vim = cx.entity();
            handle.update(cx, |_, cx| {
                cx.subscribe(&vim, |mode_indicator, vim, event, cx| match event {
                    VimEvent::Focused => {
                        mode_indicator.vim_subscription = Some(cx.observe(&vim, |_, _, cx| cx.notify()));
                        mode_indicator.vim = Some(vim.downgrade());
                    }
                })
                .detach()
            })
        })
        .detach();

        let handle = cx.entity();
        let window_handle = window.window_handle();
        cx.observe_new::<TerminalView>(move |_, window, cx| {
            let Some(window) = window else {
                return;
            };
            if window.window_handle() != window_handle {
                return;
            }
            let terminal_view = cx.entity();
            handle.update(cx, |_, cx| {
                cx.subscribe(&terminal_view, |this, terminal_view, event, cx| match event {
                    TerminalEvent::Focused | TerminalEvent::ToggleViMode(_) => {
                        this.terminal = Some(terminal_view.downgrade());
                        cx.notify()
                    }
                })
                .detach()
            })
        })
        .detach();

        Self {
            vim: None,
            terminal: None,
            pending_keys: None,
            vim_subscription: None,
        }
    }

    fn update_pending_keys(&mut self, window: &mut Window, cx: &App) {
        self.pending_keys = window
            .pending_input_keystrokes()
            .map(|keystrokes| text_for_keystrokes(keystrokes, cx));
    }

    fn vim(&self) -> Option<Entity<Vim>> {
        self.vim.as_ref().and_then(|vim| vim.upgrade())
    }

    fn current_operators_description(&self, vim: Entity<Vim>, cx: &mut Context<Self>) -> String {
        let recording = Vim::globals(cx)
            .recording_register
            .map(|reg| format!("recording @{reg} "))
            .into_iter();

        let vim = vim.read(cx);
        recording
            .chain(cx.global::<VimGlobals>().pre_count.map(|count| format!("{}", count)))
            .chain(vim.selected_register.map(|reg| format!("\"{reg}")))
            .chain(vim.operator_stack.iter().map(|item| item.status()))
            .chain(cx.global::<VimGlobals>().post_count.map(|count| format!("{}", count)))
            .collect::<Vec<_>>()
            .join("")
    }
}

impl Render for ModeIndicator {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let icon_size = StatusBarSettings::get_global(cx).icon_size;
        let vim = self.vim();
        let Some(vim) = vim else {
            return div().hidden().into_any_element();
        };

        let terminal = self.terminal.as_ref().and_then(|t| t.upgrade());

        let vim_readable = vim.read(cx);
        let status_label = vim_readable.status_label.clone();
        let temp_mode = vim_readable.temp_mode;
        let mode = match terminal {
            Some(term) => {
                let focused = term.read(cx).focus_handle(cx).is_focused(window);
                let vi_mode = term.read(cx).entity().read(cx).vi_mode_enabled();
                match (focused, vi_mode) {
                    (true, true) => vim::Mode::TerminalNormal,
                    (true, false) => vim::Mode::Terminal,
                    _ => vim_readable.mode,
                }
            }
            None => vim_readable.mode,
        };

        let theme = cx.theme();
        let colors = theme.colors();
        let system_transparent = gpui::hsla(0.0, 0.0, 0.0, 0.0);
        let vim_mode_text = colors.vim_mode_text;
        let bg_color = match mode {
            vim::Mode::Normal => colors.vim_normal_background,
            vim::Mode::Insert => colors.vim_insert_background,
            vim::Mode::Replace => colors.vim_replace_background,
            vim::Mode::Visual => colors.vim_visual_background,
            vim::Mode::VisualLine => colors.vim_visual_line_background,
            vim::Mode::VisualBlock => colors.vim_visual_block_background,
            vim::Mode::HelixNormal => colors.vim_helix_normal_background,
            vim::Mode::HelixSelect => colors.vim_helix_select_background,
            vim::Mode::Terminal => colors.vim_insert_background,
            vim::Mode::TerminalNormal => colors.vim_normal_background,
        };

        let (label, mode): (SharedString, Option<SharedString>) = if let Some(label) = status_label {
            (label, None)
        } else {
            let mode_str = if temp_mode {
                format!("(insert) {}", mode)
            } else {
                mode.to_string()
            };

            let current_operators_description = self.current_operators_description(vim.clone(), cx);
            let pending = self.pending_keys.as_ref().unwrap_or(&current_operators_description);
            (pending.into(), Some(mode_str.into()))
        };
        h_flex()
            .gap_1()
            .when(!label.is_empty(), |el| {
                el.child(
                    Label::new(label)
                        .line_height_style(LineHeightStyle::UiLabel)
                        .weight(FontWeight::MEDIUM),
                )
            })
            .when_some(mode, |el, mode| {
                el.child(
                    Button::new("vim-mode-button", &mode)
                        .label_size(icon_size.label_size())
                        .style(ButtonStyle::Background(bg_color))
                        .when(
                            bg_color != system_transparent && vim_mode_text != system_transparent,
                            |el| el.color(Color::Custom(vim_mode_text)),
                        )
                        .tooltip(Tooltip::text(format!("Active mode: {}", mode))),
                )
            })
            .into_any()
    }
}

impl StatusItemView for ModeIndicator {
    fn set_active_pane_item(
        &mut self,
        _active_pane_item: Option<&dyn ItemHandle>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) {
    }
}
