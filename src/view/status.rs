use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::Stylize;
use ratatui::text::Line;
use ratatui::widgets::Paragraph;

use super::style::{mode_block, words};
use super::toast::toast_span;
use crate::editor::Mode;
use crate::tui::{App, Focus};

/// The name of the mode the status bar shows for `focus`.
pub(super) fn mode_name(focus: &Focus) -> &'static str {
    match focus {
        Focus::Search => "SEARCH",
        Focus::Popup(popup) if popup.picker.is_some() => "DATE",
        Focus::Popup(popup) => match popup.editor.mode {
            Mode::Insert => "INSERT",
            Mode::Normal => "NORMAL",
            Mode::Visual => "VISUAL",
        },
        Focus::Panel => "PANEL",
        Focus::List => "LIST",
        Focus::Help(_) => "HELP",
    }
}

/// The mode shown for `focus`: `HISTORY` in place of `LIST` in the History.
pub(super) fn status_mode(app: &App, focus: &Focus) -> &'static str {
    if app.in_history && matches!(focus, Focus::List) {
        return "HISTORY";
    }

    mode_name(focus)
}

/// Draws the status bar: mode block and active filters on the left, or the toast in their place, the keys of a command under way and `? help` on the right.
pub(super) fn draw_status(frame: &mut Frame, app: &App, area: Rect) {
    let mode = status_mode(app, &app.focus);

    let right = right_side(app, mode);
    let left = left_side(app, mode, (area.width as usize).saturating_sub(right.width()));

    frame.render_widget(Paragraph::new(left), area);
    frame.render_widget(Paragraph::new(right).right_aligned(), area);
}

/// The mode block, then the toast cut to fit in `width` columns, or the search and filters when no toast shows.
fn left_side(app: &App, mode: &str, width: usize) -> Line<'static> {
    let theme = &app.theme;

    let mut left = Line::from_iter([mode_block(theme, mode, true), " ".into()]);

    if let Some(toast) = app.toast.as_ref().filter(|_| !matches!(app.focus, Focus::Search)) {
        let room = width.saturating_sub(left.width() + 1);
        left.push_span(toast_span(theme, app.icons, toast, room));

        return left;
    }

    left.extend(words(theme, &filters_shown(app), None));

    left
}

/// The keys of a command under way, then `? help` except in `INSERT`, `SEARCH` and `HELP`.
fn right_side(app: &App, mode: &str) -> Line<'static> {
    let theme = &app.theme;

    let mut right = Line::from_iter([app.pending().fg(theme.accent), " ".into()]);

    if !matches!(mode, "INSERT" | "SEARCH" | "HELP") {
        right.extend(["?".bold(), " help ".fg(theme.tertiary)]);
    }

    right
}

/// The search being typed with its cursor, else the active filter and search.
fn filters_shown(app: &App) -> String {
    if matches!(app.focus, Focus::Search) {
        return format!("/{}▌", app.search);
    }

    let search = (!app.search.is_empty()).then(|| format!("/{}", app.search));

    [app.filter.clone(), search].into_iter().flatten().collect::<Vec<_>>().join("  ")
}

#[cfg(test)]
mod tests;
