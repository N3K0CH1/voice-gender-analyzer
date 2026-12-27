//! Pure-Rust keyboard shortcut router shared across Desktop and Android hardware keyboards
//! (tablets, Samsung DeX, Chromebooks).

#[derive(Clone, Debug, Default)]
pub struct ShortcutContext {
    pub is_analyzing: bool,
    pub mode: i32,
    pub has_result: bool,
    pub live_active: bool,
    pub can_export: bool,
    pub has_desktop_hw: bool,
    pub identity_confirmed: bool,
    pub focus_mode: bool,
    pub has_toast: bool,
    pub show_onboarding: bool,
    pub show_onboarding_lang_menu: bool,
    pub show_help: bool,
    pub show_cmd_palette: bool,
    pub show_export_menu: bool,
    pub show_lang_menu: bool,
    pub show_takes_menu: bool,
    pub show_prompt_menu: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ShortcutAction {
    None,
    CloseOnboardingLangMenu,
    CloseOnboarding,
    CloseCmdPalette,
    CloseExportMenu,
    CloseLangMenu,
    CloseTakesMenu,
    ClosePromptMenu,
    CloseHelp,
    ExitFocusMode,
    DismissToast,
    CancelLive,
    LeaveSettings,
    ToggleHelp,
    ToggleExportMenu,
    ToggleCmdPalette,
    ToggleFocusMode,
    ToggleInspector,
    ToggleCompactHero,
    OpenSettings,
    OpenAudio,
    GoLive,
    StartLive,
    StopLive,
    CopyReport,
    StepScale(i32), // +1, -1, 0 (reset 100%)
    PlayToggle,
    SeekRelative(f64),
    PrevTake,
    NextTake,
    SelectTab(i32),
    OpenHelp,
}

pub fn route_shortcut(ctx: &ShortcutContext, key: &str, ctrl: bool) -> ShortcutAction {
    if ctx.is_analyzing {
        return ShortcutAction::None;
    }
    let k = key.to_ascii_lowercase();

    if k == "escape" {
        if ctx.show_cmd_palette {
            return ShortcutAction::CloseCmdPalette;
        }
        if ctx.show_onboarding_lang_menu {
            return ShortcutAction::CloseOnboardingLangMenu;
        }
        if ctx.show_onboarding {
            return if ctx.identity_confirmed {
                ShortcutAction::CloseOnboarding
            } else {
                ShortcutAction::None
            };
        }
        if ctx.show_export_menu {
            return ShortcutAction::CloseExportMenu;
        }
        if ctx.show_lang_menu {
            return ShortcutAction::CloseLangMenu;
        }
        if ctx.show_takes_menu {
            return ShortcutAction::CloseTakesMenu;
        }
        if ctx.show_prompt_menu {
            return ShortcutAction::ClosePromptMenu;
        }
        if ctx.show_help {
            return ShortcutAction::CloseHelp;
        }
        if ctx.focus_mode {
            return ShortcutAction::ExitFocusMode;
        }
        if ctx.has_toast {
            return ShortcutAction::DismissToast;
        }
        if ctx.mode == 2 {
            return ShortcutAction::CancelLive;
        }
        if ctx.mode == 3 {
            return ShortcutAction::LeaveSettings;
        }
        return ShortcutAction::None;
    }

    // Mandatory first-launch onboarding blocks all other shortcuts
    if ctx.show_onboarding && !ctx.identity_confirmed {
        return ShortcutAction::None;
    }

    // Ctrl+K toggles Command Palette Spotlight anywhere
    if ctrl && k == "k" {
        return ShortcutAction::ToggleCmdPalette;
    }

    if ctx.show_cmd_palette {
        return ShortcutAction::None;
    }

    // F1 toggles Help modal even if another modal or popover is open
    if k == "f1" {
        return ShortcutAction::ToggleHelp;
    }

    // Ctrl+E toggles Export popover even when it is already open
    if ctrl && k == "e" {
        if ctx.show_export_menu {
            return ShortcutAction::CloseExportMenu;
        }
        if ctx.can_export && !ctx.show_help && !ctx.show_onboarding && ctx.mode != 3 && !ctx.focus_mode {
            return ShortcutAction::ToggleExportMenu;
        }
        return ShortcutAction::None;
    }

    let modal_open = ctx.show_onboarding
        || ctx.show_onboarding_lang_menu
        || ctx.show_help
        || ctx.show_export_menu
        || ctx.show_lang_menu
        || ctx.show_takes_menu
        || ctx.show_prompt_menu;
    if modal_open {
        return ShortcutAction::None;
    }

    if ctrl {
        return match k.as_str() {
            "o" => ShortcutAction::OpenAudio,
            "," => ShortcutAction::OpenSettings,
            "r" => {
                if ctx.mode == 2 || ctx.focus_mode {
                    if ctx.live_active {
                        ShortcutAction::StopLive
                    } else {
                        ShortcutAction::StartLive
                    }
                } else {
                    ShortcutAction::GoLive
                }
            }
            "l" => ShortcutAction::GoLive,
            "c" if ctx.has_result => ShortcutAction::CopyReport,
            "+" | "=" if ctx.has_desktop_hw => ShortcutAction::StepScale(1),
            "-" | "_" if ctx.has_desktop_hw => ShortcutAction::StepScale(-1),
            "0" if ctx.has_desktop_hw => ShortcutAction::StepScale(0),
            "left" if ctx.mode == 1 && !ctx.focus_mode => ShortcutAction::SeekRelative(-5.0),
            "right" if ctx.mode == 1 && !ctx.focus_mode => ShortcutAction::SeekRelative(5.0),
            _ => ShortcutAction::None,
        };
    }

    match k.as_str() {
        "?" => ShortcutAction::OpenHelp,
        "f" => ShortcutAction::ToggleFocusMode,
        "h" if ctx.mode == 1 && ctx.has_result && !ctx.focus_mode => {
            ShortcutAction::ToggleCompactHero
        }
        "i" if ctx.mode == 1 && ctx.has_result && !ctx.focus_mode => ShortcutAction::ToggleInspector,
        "l" if !ctx.focus_mode => ShortcutAction::GoLive,
        "space" => {
            if ctx.focus_mode || ctx.mode == 2 {
                if ctx.live_active {
                    ShortcutAction::StopLive
                } else {
                    ShortcutAction::StartLive
                }
            } else if ctx.mode == 1 {
                ShortcutAction::PlayToggle
            } else {
                ShortcutAction::None
            }
        }
        "left" if ctx.mode == 1 && !ctx.focus_mode => ShortcutAction::SeekRelative(-2.0),
        "right" if ctx.mode == 1 && !ctx.focus_mode => ShortcutAction::SeekRelative(2.0),
        "[" if ctx.mode == 1 && !ctx.focus_mode => ShortcutAction::PrevTake,
        "]" if ctx.mode == 1 && !ctx.focus_mode => ShortcutAction::NextTake,
        "1" if !ctx.focus_mode && ctx.mode != 3 && ctx.has_result => ShortcutAction::SelectTab(0),
        "2" if !ctx.focus_mode && ctx.mode != 3 && ctx.has_result => ShortcutAction::SelectTab(1),
        "3" if !ctx.focus_mode && ctx.mode != 3 && ctx.has_result => ShortcutAction::SelectTab(2),
        "4" if !ctx.focus_mode && ctx.mode != 3 && ctx.has_result => ShortcutAction::SelectTab(3),
        "5" if !ctx.focus_mode && ctx.mode != 3 && ctx.has_result => ShortcutAction::SelectTab(4),
        "6" if !ctx.focus_mode && ctx.mode != 3 && ctx.has_result => ShortcutAction::SelectTab(5),
        _ => ShortcutAction::None,
    }
}
