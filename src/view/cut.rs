use ratatui::style::Style;
use ratatui::text::Span;

/// `text` as it is when it fits in `room` columns, else its start and `…`, cut between graphemes.
pub(super) fn cut(text: &str, room: usize) -> String {
    if drawn_width(text) <= room {
        return text.to_string();
    }

    format!("{}…", fitting(text, room.saturating_sub(1)))
}

/// The start of `text` that fits in `room` columns, cut between graphemes.
pub(super) fn fitting(text: &str, room: usize) -> String {
    graphemes(text)
        .into_iter()
        .scan(0, |used, grapheme| {
            *used += symbol_width(&grapheme);
            Some((*used, grapheme))
        })
        .take_while(|(used, _)| *used <= room)
        .map(|(_, grapheme)| grapheme)
        .collect()
}

/// `text` followed by the spaces that fill `room` columns.
pub(super) fn padded(text: &str, room: usize) -> String {
    let blank = room.saturating_sub(drawn_width(text));

    format!("{text}{}", " ".repeat(blank))
}

/// One span per grapheme of `text`.
pub(super) fn grapheme_spans(text: &str, style: Style) -> Vec<Span<'static>> {
    // A `Line` places the next span by the width of the whole string, which counts a lam-alef pair
    // as one column where ratatui draws two.
    graphemes(text).into_iter().map(|grapheme| Span::styled(grapheme, style)).collect()
}

/// Columns ratatui draws `text` over, grapheme by grapheme.
pub(super) fn drawn_width(text: &str) -> usize {
    graphemes(text).iter().map(|grapheme| symbol_width(grapheme)).sum()
}

/// The graphemes of `text` as ratatui draws them.
fn graphemes(text: &str) -> Vec<String> {
    Span::raw(text)
        .styled_graphemes(Style::new())
        .map(|grapheme| grapheme.symbol.to_string())
        .collect()
}

/// Columns of one grapheme.
fn symbol_width(grapheme: &str) -> usize {
    Span::raw(grapheme).width()
}

#[cfg(test)]
mod tests;
