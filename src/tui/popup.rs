use super::changes::Saved;
use super::picker::shift;
use super::*;

/// What the popup's text becomes once submitted.
#[derive(Clone)]
pub enum Target {
    /// A new task.
    Add,
    /// A new line for the task with this number.
    Edit(usize),
}

/// The centred field where a task is typed.
#[derive(Clone)]
pub struct Popup {
    /// The text being typed.
    pub editor: Editor,
    /// What the text is for.
    pub target: Target,
    /// Row picked among the completions of the tag being typed.
    pub selected: usize,
    /// Date picked in the date picker, open while set.
    pub picker: Option<Date>,
}

impl Popup {
    /// A popup opened on `editor`, the first completion and no picker.
    pub fn new(editor: Editor, target: Target) -> Self {
        Self {
            editor,
            target,
            selected: 0,
            picker: None,
        }
    }

    /// Whether `key` opens the help instead of being typed: `?` in the date picker, or outside insert mode with no command pending.
    fn opens_help(&self, key: KeyEvent) -> bool {
        key.code == KeyCode::Char('?')
            && !modified(&key)
            && (self.picker.is_some() || (self.editor.mode != Mode::Insert && self.editor.pending().is_empty()))
    }

    /// The date picked after `key`, from `date`: `Enter` writes it in the text and `Esc` drops it, both closing the picker.
    fn picker_key(&mut self, date: Date, key: KeyEvent) -> Option<Date> {
        match key.code {
            _ if modified(&key) => Some(date),
            KeyCode::Enter => {
                self.editor.complete_date(date);
                None
            }
            KeyCode::Esc => None,
            code => Some(shift(date, code)),
        }
    }

    /// Applies `key` to the completions `names`, the one at `selected` picked; tells whether it was theirs.
    fn completion_key(&mut self, key: KeyEvent, names: &[(String, usize)], selected: usize) -> bool {
        if names.is_empty() {
            return false;
        }

        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);

        match (key.code, ctrl) {
            (KeyCode::Down, _) | (KeyCode::Char('n'), true) => self.selected = (selected + 1).min(names.len() - 1),
            (KeyCode::Up, _) | (KeyCode::Char('p'), true) => self.selected = selected.saturating_sub(1),
            (KeyCode::Tab, _) => {
                self.editor.complete(&names[selected].0);
                self.selected = 0;
            }
            _ => return false,
        }

        true
    }
}

impl App {
    /// Applies a key typed in the popup, to the date picker when open, arrows and `Tab` to the completions when shown; tells whether to write.
    pub(super) fn popup_key(&mut self, key: KeyEvent) -> bool {
        let (names, selected) = self.completions();
        let Focus::Popup(popup) = &mut self.focus else {
            unreachable!("the popup is open");
        };

        if popup.opens_help(key) {
            self.open_help();
            return false;
        }

        if let Some(date) = popup.picker {
            popup.picker = popup.picker_key(date, key);
            return false;
        }

        if popup.completion_key(key, &names, selected) {
            return false;
        }

        popup.selected = 0;
        let outcome = popup.editor.handle_key(key);

        if popup.editor.date_key().is_some() {
            popup.picker = Some(self.today);
        }

        self.apply_outcome(outcome)
    }

    /// Carries out what a key did to the popup's text; tells whether to write.
    fn apply_outcome(&mut self, outcome: Outcome) -> bool {
        match outcome {
            Outcome::Continue => false,
            Outcome::Notice(notice) => {
                self.notify(notice);
                false
            }
            Outcome::Copy(text) if text.is_empty() => {
                self.notify(Notice::NothingToCopy);
                false
            }
            Outcome::Copy(text) => {
                self.copy = Some(Clip::Part(text));
                false
            }
            outcome => self.close_popup(outcome),
        }
    }

    /// The text the popup held when it opened.
    pub(super) fn opening_text(&self, target: &Target) -> String {
        match target {
            Target::Add => String::new(),
            Target::Edit(number) => self.todos[number - 1].to_line().replace(crate::todo::is_control, " "),
        }
    }

    /// Closes the popup, adding or editing the task when its text was submitted, and tells whether the file must be rewritten; a refused line keeps the popup open.
    fn close_popup(&mut self, outcome: Outcome) -> bool {
        let Focus::Popup(popup) = std::mem::replace(&mut self.focus, Focus::List) else {
            unreachable!("the popup is open");
        };
        let earlier = self.toast.take();

        let saved = match (outcome, &popup.target) {
            (Outcome::Submit, Target::Add) => self.add(&popup.editor.text),
            (Outcome::Submit, Target::Edit(number)) => self.edit(*number, &popup.editor.text),
            (Outcome::Cancel, target) if popup.editor.text != self.opening_text(target) => {
                self.notify(Notice::Discarded);
                Saved::Unchanged
            }
            _ => Saved::Unchanged,
        };

        if saved == Saved::Refused {
            self.focus = Focus::Popup(popup);
        }

        let earlier_refusal = is_refusal(earlier.as_ref());

        if self.toast.is_none() && !earlier_refusal {
            self.toast = earlier;
        }
        saved == Saved::Written
    }
}

#[cfg(test)]
mod tests;
