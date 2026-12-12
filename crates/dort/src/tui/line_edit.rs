use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use std::ops::Deref;
use unicode_segmentation::UnicodeSegmentation;

#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Cursor(Option<usize>);

impl Cursor {
    pub fn at(self, text: &str) -> usize {
        let at = self.0.unwrap_or(text.len());
        if at >= text.len() {
            return text.len();
        }
        text.grapheme_indices(true)
            .map(|(index, _)| index)
            .chain([text.len()])
            .find(|index| *index >= at)
            .unwrap_or(text.len())
    }

    pub fn replace(&mut self, text: &mut String, range: std::ops::Range<usize>, value: &str) {
        let end = range.start + value.len();
        text.replace_range(range, value);
        self.0 = Some(end);
    }

    pub fn insert(&mut self, text: &mut String, value: &str) {
        let at = self.at(text);
        self.replace(text, at..at, value);
    }

    pub fn key(&mut self, text: &mut String, key: KeyEvent, limit: usize) -> bool {
        if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('u') {
            text.clear();
            *self = Self::default();
            return true;
        }
        if key
            .modifiers
            .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT | KeyModifiers::SUPER)
        {
            return false;
        }
        let at = self.at(text);
        let prev = || {
            text[..at]
                .grapheme_indices(true)
                .next_back()
                .map_or(0, |(i, _)| i)
        };
        let next = || at + text[at..].graphemes(true).next().map_or(0, str::len);
        self.0 = match key.code {
            KeyCode::Left => Some(prev()),
            KeyCode::Right => Some(next()),
            KeyCode::Home => Some(0),
            KeyCode::End => None,
            KeyCode::Backspace => {
                let start = prev();
                text.replace_range(start..at, "");
                Some(start)
            }
            KeyCode::Delete => {
                let end = next();
                text.replace_range(at..end, "");
                Some(at)
            }
            KeyCode::Char(c) if !c.is_control() && text.len() + c.len_utf8() <= limit => {
                text.insert(at, c);
                Some(at + c.len_utf8())
            }
            _ => return false,
        };
        true
    }
}

#[derive(Clone, Default)]
pub(super) struct LineEdit {
    text: String,
    cursor: Cursor,
}

impl LineEdit {
    pub fn as_str(&self) -> &str {
        &self.text
    }

    pub fn cursor(&self) -> usize {
        self.cursor.at(&self.text)
    }

    pub fn clear(&mut self) {
        self.text.clear();
        self.cursor = Cursor::default();
    }

    pub fn key(&mut self, key: KeyEvent) {
        self.cursor.key(&mut self.text, key, 4096);
    }

    pub fn key_limited(&mut self, key: KeyEvent, limit: usize) -> bool {
        self.cursor.key(&mut self.text, key, limit)
    }

    pub fn replace(&mut self, range: std::ops::Range<usize>, value: &str) {
        self.cursor.replace(&mut self.text, range, value);
    }

    pub fn insert(&mut self, value: &str) {
        self.cursor.insert(&mut self.text, value);
    }
}

impl From<String> for LineEdit {
    fn from(text: String) -> Self {
        Self {
            text,
            cursor: Cursor::default(),
        }
    }
}

impl From<&str> for LineEdit {
    fn from(text: &str) -> Self {
        text.to_owned().into()
    }
}

impl Deref for LineEdit {
    type Target = str;

    fn deref(&self) -> &str {
        &self.text
    }
}

impl std::fmt::Debug for LineEdit {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.text.fmt(f)
    }
}

impl PartialEq<&str> for LineEdit {
    fn eq(&self, other: &&str) -> bool {
        self.as_str() == *other
    }
}

impl std::borrow::Borrow<str> for LineEdit {
    fn borrow(&self) -> &str {
        self.as_str()
    }
}
impl PartialEq for LineEdit {
    fn eq(&self, other: &Self) -> bool {
        self.text == other.text
    }
}
impl PartialEq<str> for LineEdit {
    fn eq(&self, other: &str) -> bool {
        self.text == other
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn edits_at_grapheme_boundaries() {
        let mut edit = LineEdit::from("abc界e\u{301}");
        let mut key = |code| {
            edit.key(KeyEvent::new(code, KeyModifiers::NONE));
            edit.to_string()
        };
        key(KeyCode::Left);
        assert_eq!(key(KeyCode::Char('x')), "abc界xe\u{301}");
        assert_eq!(key(KeyCode::Delete), "abc界x");
        key(KeyCode::Home);
        key(KeyCode::Right);
        assert_eq!(key(KeyCode::Backspace), "bc界x");
        key(KeyCode::End);
        assert_eq!(key(KeyCode::Char('!')), "bc界x!");
    }
}
