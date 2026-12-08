use yamt_settings::{Ai, Theme};

use crate::args::StartScreen;
use crate::window::WindowKind;

// wry 0.57 injects it at document start (webkitgtk/mod.rs:822, wkwebview/mod.rs:787): "after the
// document element is created, but before any other content is loaded" (WKUserScriptInjectionTime).
pub(crate) fn start_script(theme: Theme, kind: WindowKind, ai: Ai) -> String {
    let ai_line = match (kind, ai) {
        (WindowKind::Range { .. }, Ai::On) => " document.documentElement.dataset.ai = \"on\";",
        (WindowKind::Range { .. }, Ai::Off)
        | (WindowKind::Compare { .. } | WindowKind::Merge, Ai::Off | Ai::On) => "",
    };
    let open_line = match kind {
        WindowKind::Compare {
            start: StartScreen::MergeRequests,
        }
        | WindowKind::Range {
            start: StartScreen::MergeRequests,
        } => " document.documentElement.dataset.open = \"mergeRequests\";",
        WindowKind::Compare {
            start: StartScreen::Files,
        }
        | WindowKind::Range {
            start: StartScreen::Files,
        }
        | WindowKind::Merge => "",
    };
    format!(
        "document.documentElement.dataset.theme = \"{}\"; document.documentElement.dataset.window = \"{}\";{ai_line}{open_line}",
        theme.name(),
        kind.name()
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const COMPARE: WindowKind = WindowKind::Compare {
        start: StartScreen::Files,
    };
    const RANGE: WindowKind = WindowKind::Range {
        start: StartScreen::Files,
    };

    #[test]
    fn the_start_script_names_the_theme_and_the_window() {
        assert_eq!(
            start_script(Theme::Light, WindowKind::Merge, Ai::Off),
            r#"document.documentElement.dataset.theme = "light"; document.documentElement.dataset.window = "merge";"#
        );
        assert_eq!(
            start_script(Theme::Dark, COMPARE, Ai::Off),
            r#"document.documentElement.dataset.theme = "dark"; document.documentElement.dataset.window = "compare";"#
        );
        assert_eq!(
            start_script(Theme::ZedLight, WindowKind::Merge, Ai::Off),
            r#"document.documentElement.dataset.theme = "zed-light"; document.documentElement.dataset.window = "merge";"#
        );
        assert_eq!(
            start_script(Theme::Dark, RANGE, Ai::Off),
            r#"document.documentElement.dataset.theme = "dark"; document.documentElement.dataset.window = "range";"#
        );
    }

    // The page builds its agent client only under `data-ai`; a merge or compare page must never get it.
    #[test]
    fn the_start_script_marks_ai_only_for_a_range_window_with_ai_on() {
        assert_eq!(
            start_script(Theme::Dark, RANGE, Ai::On),
            r#"document.documentElement.dataset.theme = "dark"; document.documentElement.dataset.window = "range"; document.documentElement.dataset.ai = "on";"#
        );
        assert!(!start_script(Theme::Dark, RANGE, Ai::Off).contains("dataset.ai"));
        for kind in [WindowKind::Merge, COMPARE] {
            assert!(!start_script(Theme::Dark, kind, Ai::On).contains("dataset.ai"));
        }
    }

    #[test]
    fn the_start_script_opens_the_merge_request_page_only_for_compare_and_range_with_mr() {
        assert_eq!(
            start_script(
                Theme::Dark,
                WindowKind::Compare {
                    start: StartScreen::MergeRequests
                },
                Ai::Off
            ),
            r#"document.documentElement.dataset.theme = "dark"; document.documentElement.dataset.window = "compare"; document.documentElement.dataset.open = "mergeRequests";"#
        );
        let range_on_the_page = WindowKind::Range {
            start: StartScreen::MergeRequests,
        };
        assert_eq!(
            start_script(Theme::Dark, range_on_the_page, Ai::On),
            r#"document.documentElement.dataset.theme = "dark"; document.documentElement.dataset.window = "range"; document.documentElement.dataset.ai = "on"; document.documentElement.dataset.open = "mergeRequests";"#
        );
        for kind in [WindowKind::Merge, COMPARE, RANGE] {
            assert!(!start_script(Theme::Dark, kind, Ai::Off).contains("dataset.open"));
        }
    }
}
