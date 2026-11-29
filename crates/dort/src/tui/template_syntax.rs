//! Jinja highlighting for template text. Presentation only: no byte of the text changes.
use super::components::{self as ui, reader};
use crate::tui::appearance::TextRole;
use ratatui::{
    style::Style,
    text::{Line, Span, Text},
};
use std::{borrow::Cow, ops::Range};
use unicode_segmentation::UnicodeSegmentation;
use unicode_width::UnicodeWidthStr;

/// Jinja words that read as structure inside a tag.
const KEYWORDS: [&str; 12] = [
    "if", "elif", "else", "endif", "for", "endfor", "set", "in", "is", "not", "and", "or",
];

/// One class of template text. Each class keeps its own existing text role.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Token {
    /// Literal template text between tags.
    Text,
    /// `{{ ... }}`.
    Expression,
    /// `{% ... %}`.
    Statement,
    /// `{# ... #}`.
    Comment,
    /// A quoted string inside a tag.
    String,
    /// A Jinja word inside a tag.
    Keyword,
}

impl Token {
    /// Text keeps the value style. The others use a distinct role and leave red for blockers.
    pub(super) fn style(self) -> Style {
        match self {
            Self::Text => TextRole::Value.style(),
            Self::Expression => TextRole::Label.style(),
            Self::Statement => TextRole::Heading.style(),
            Self::Comment => TextRole::Note.style(),
            Self::String => TextRole::Success.style(),
            Self::Keyword => TextRole::Warning.style(),
        }
    }
}

/// One template line as styled spans. Joined span text is exactly `text`.
pub(super) fn line(text: &str) -> Line<'static> {
    let mut spans = Vec::new();
    for (range, token) in Runs::new(text) {
        push(&mut spans, token.style(), &text[range]);
    }
    Line::from(spans)
}

/// Cells `left .. left + width` of one template line. Never wider than `width`.
pub(super) fn visible(text: &str, left: usize, width: usize) -> Line<'static> {
    let mut spans = Vec::new();
    let mut runs = Runs::new(text);
    let mut current = runs.next();
    let mut column = 0;
    for (offset, grapheme) in text.grapheme_indices(true) {
        while current
            .as_ref()
            .is_some_and(|(range, _)| range.end <= offset)
        {
            current = runs.next();
        }
        let token = current.as_ref().map_or(Token::Text, |(_, token)| *token);
        let shown = display(grapheme);
        let end = column + shown.width();
        if end > left + width {
            break;
        }
        if end > left {
            if column >= left {
                push(&mut spans, token.style(), &shown);
            } else {
                push(&mut spans, token.style(), &" ".repeat(end - left));
            }
        }
        column = end;
    }
    Line::from(spans)
}

/// A template file report. Contents lines keep their frame and highlight the text inside.
pub(super) fn source(body: &str) -> Text<'static> {
    Text::from(
        body.split_terminator('\n')
            .enumerate()
            .map(|(index, text)| match framed(text) {
                Some(line) => line,
                None => reader::review_line(index, text),
            })
            .collect::<Vec<_>>(),
    )
}

/// A `|text|` contents line, with the text between the frames styled.
fn framed(text: &str) -> Option<Line<'static>> {
    let text = text.strip_prefix('|')?.strip_suffix('|')?;
    let mut spans = vec![Span::raw("|")];
    spans.extend(line(text).spans);
    spans.push(Span::raw("|"));
    Some(Line::from(spans))
}

fn push(spans: &mut Vec<Span<'static>>, style: Style, text: &str) {
    match spans.last_mut() {
        Some(last) if last.style == style => last.content.to_mut().push_str(text),
        _ => spans.push(Span::styled(text.to_owned(), style)),
    }
}

/// Terminal text for one grapheme. Tabs and control characters stay escaped.
pub(super) fn display(grapheme: &str) -> Cow<'_, str> {
    if grapheme == "\t" {
        "    ".into()
    } else if grapheme.chars().any(|c| {
        c.is_control()
            || matches!(c, '\u{061c}' | '\u{200e}'..='\u{200f}' | '\u{2028}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
    }) {
        ui::inline(grapheme).into()
    } else {
        grapheme.into()
    }
}

/// One line at a time, in order. Each run is one token class.
struct Runs<'a> {
    line: &'a str,
    pos: usize,
    tag: Option<Tag>,
}

/// An open tag. `body_end` is the closer or, when the tag never closes, the line end.
#[derive(Clone, Copy)]
struct Tag {
    class: Token,
    body_end: usize,
    closer_end: usize,
}

impl<'a> Runs<'a> {
    fn new(line: &'a str) -> Self {
        Self {
            line,
            pos: 0,
            tag: None,
        }
    }

    /// The run at `pos` inside an open tag. Stays inside the tag body.
    fn piece(&self, tag: Tag) -> (usize, Token) {
        let bytes = self.line.as_bytes();
        let start = self.pos;
        if tag.class == Token::Comment {
            return (tag.body_end, Token::Comment);
        }
        match bytes[start] {
            quote @ (b'"' | b'\'') => {
                let mut index = start + 1;
                while index < tag.body_end {
                    match bytes[index] {
                        b'\\' => index += 2,
                        byte if byte == quote => return (index + 1, Token::String),
                        _ => index += 1,
                    }
                }
                (tag.body_end, Token::String)
            }
            byte if word_start(byte) => {
                let mut index = start;
                while index < tag.body_end && word_byte(bytes[index]) {
                    index += 1;
                }
                let word = &self.line[start..index];
                let class = if KEYWORDS.contains(&word) {
                    Token::Keyword
                } else {
                    tag.class
                };
                (index, class)
            }
            // Tag text runs to the next quote or word start. Byte steps stay inside a
            // multi-byte character, and every run end above lands on a character boundary.
            _ => {
                let mut index = start + 1;
                while index < tag.body_end
                    && !matches!(bytes[index], b'"' | b'\'')
                    && !word_start(bytes[index])
                {
                    index += 1;
                }
                (index, tag.class)
            }
        }
    }
}

impl Iterator for Runs<'_> {
    type Item = (Range<usize>, Token);

    fn next(&mut self) -> Option<(Range<usize>, Token)> {
        loop {
            if let Some(tag) = self.tag {
                if self.pos < tag.body_end {
                    let start = self.pos;
                    let (end, class) = self.piece(tag);
                    self.pos = end;
                    return Some((start..end, class));
                }
                self.tag = None;
                if self.pos < tag.closer_end {
                    let start = self.pos;
                    self.pos = tag.closer_end;
                    return Some((start..tag.closer_end, tag.class));
                }
                continue;
            }
            if self.pos >= self.line.len() {
                return None;
            }
            match opener(self.line, self.pos) {
                None => {
                    let start = self.pos;
                    self.pos = self.line.len();
                    return Some((start..self.pos, Token::Text));
                }
                Some((at, class, closer)) => {
                    if at > self.pos {
                        let start = self.pos;
                        self.pos = at;
                        return Some((start..at, Token::Text));
                    }
                    self.tag = Some(Tag::open(self.line, at, class, closer));
                    self.pos = at + 2;
                    return Some((at..self.pos, class));
                }
            }
        }
    }
}

impl Tag {
    /// Find the closer outside a quoted string. A comment has no strings.
    fn open(line: &str, at: usize, class: Token, closer: [u8; 2]) -> Self {
        let bytes = line.as_bytes();
        let mut index = at + 2;
        let strings = class != Token::Comment;
        let mut quote = 0;
        while index + 1 < bytes.len() {
            if quote == 0 {
                if bytes[index] == closer[0] && bytes[index + 1] == closer[1] {
                    return Self {
                        class,
                        body_end: index,
                        closer_end: index + 2,
                    };
                }
                match bytes[index] {
                    byte @ (b'"' | b'\'') if strings => quote = byte,
                    _ => (),
                }
            } else if bytes[index] == b'\\' {
                index += 1;
            } else if bytes[index] == quote {
                quote = 0;
            }
            index += 1;
        }
        Self {
            class,
            body_end: line.len(),
            closer_end: line.len(),
        }
    }
}

/// The next tag opener at or after `from`, with the class of its text and its closer.
fn opener(line: &str, from: usize) -> Option<(usize, Token, [u8; 2])> {
    let bytes = line.as_bytes();
    for index in from..line.len().saturating_sub(1) {
        if bytes[index] != b'{' {
            continue;
        }
        match bytes[index + 1] {
            b'{' => return Some((index, Token::Expression, *b"}}")),
            b'%' => return Some((index, Token::Statement, *b"%}")),
            b'#' => return Some((index, Token::Comment, *b"#}")),
            _ => (),
        }
    }
    None
}

fn word_start(byte: u8) -> bool {
    byte.is_ascii_alphabetic() || byte == b'_'
}

fn word_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_'
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tui::appearance::TextRole;

    fn text_of(line: &Line<'_>) -> String {
        line.spans.iter().map(|span| &*span.content).collect()
    }

    /// Style of the span that holds the first byte of `needle`.
    fn style_of(text: &str, needle: &str) -> Style {
        let start = text.find(needle).expect("needle in text");
        let mut offset = 0;
        for span in line(text).spans {
            let end = offset + span.content.len();
            if (offset..end).contains(&start) {
                return span.style;
            }
            offset = end;
        }
        panic!("no span holds {needle}")
    }

    #[test]
    fn each_token_class_takes_its_own_role() {
        let text = "text {{ a }} {% if 'b' %}{# c #}";
        assert_eq!(text_of(&line(text)), text);
        assert_eq!(style_of(text, "text"), Token::Text.style());
        assert_eq!(style_of(text, "{{"), Token::Expression.style());
        assert_eq!(style_of(text, "{%"), Token::Statement.style());
        assert_eq!(style_of(text, "if"), Token::Keyword.style());
        assert_eq!(style_of(text, "'b'"), Token::String.style());
        assert_eq!(style_of(text, "#"), Token::Comment.style());
        let kinds = [
            Token::Text,
            Token::Expression,
            Token::Statement,
            Token::String,
            Token::Keyword,
            Token::Comment,
        ];
        for (index, kind) in kinds.iter().enumerate() {
            for other in &kinds[index + 1..] {
                assert_ne!(kind.style(), other.style(), "{kind:?} and {other:?}");
            }
        }
        assert_eq!(Token::Text.style(), TextRole::Value.style());
        assert_eq!(Token::Statement.style(), TextRole::Heading.style());
        assert_eq!(Token::Keyword.style(), TextRole::Warning.style());
        // Blockers use red, so highlighting leaves that role alone.
        assert!(
            kinds
                .iter()
                .all(|kind| kind.style().fg != TextRole::Blocker.style().fg)
        );
    }

    #[test]
    fn strings_and_keywords_split_inside_a_tag() {
        let text = r#"{{ "if" if not x is defined }}"#;
        assert_eq!(text_of(&line(text)), text);
        assert_eq!(style_of(text, "\"if\""), Token::String.style());
        assert_eq!(style_of(text, "if not"), Token::Keyword.style());
        assert_eq!(style_of(text, "not x"), Token::Keyword.style());
        assert_eq!(style_of(text, "is defined"), Token::Keyword.style());
        assert_eq!(style_of(text, "defined"), Token::Expression.style());
        assert_eq!(style_of(text, "}}"), Token::Expression.style());

        let quoted = "{% set a = 'it\\'s' %}";
        assert_eq!(text_of(&line(quoted)), quoted);
        assert_eq!(style_of(quoted, "set"), Token::Keyword.style());
        assert_eq!(style_of(quoted, "'it"), Token::String.style());
        assert_eq!(style_of(quoted, "%}"), Token::Statement.style());

        let comment = "{# {{ x }} if 'y' #}";
        assert_eq!(text_of(&line(comment)), comment);
        assert_eq!(style_of(comment, "if"), Token::Comment.style());
        assert_eq!(style_of(comment, "'y'"), Token::Comment.style());

        // A closer inside a string does not end the tag. A comment keeps its apostrophe.
        let closed_in_string = "{% set x = \"%}\" %} tail";
        assert_eq!(text_of(&line(closed_in_string)), closed_in_string);
        assert_eq!(style_of(closed_in_string, "%}\""), Token::String.style());
        assert_eq!(style_of(closed_in_string, "tail"), Token::Text.style());
        let apostrophe = "{# don't touch #}";
        assert_eq!(text_of(&line(apostrophe)), apostrophe);
        assert_eq!(style_of(apostrophe, "don't"), Token::Comment.style());
    }

    #[test]
    fn unterminated_tags_and_quotes_stay_safe() {
        for text in [
            "{{",
            "{%",
            "{#",
            "{",
            "}}}",
            "{{ x",
            "{{ \"open",
            "{% 'open",
            "a {{b}} {{ c",
            "{{ '\\",
        ] {
            assert_eq!(text_of(&line(text)), text);
            for left in 0..text.len() + 2 {
                for width in 0..text.len() + 2 {
                    let shown = visible(text, left, width);
                    assert_eq!(shown.width(), text_of(&shown).width());
                    assert!(shown.width() <= width, "{text:?} {left} {width}");
                }
            }
        }
        assert_eq!(style_of("{{ x", "x"), Token::Expression.style());
        assert_eq!(style_of("{{ 'x", "'x"), Token::String.style());
        assert_eq!(style_of("{% 'x", "'x"), Token::String.style());
        assert_eq!(style_of("a {{b}} {{ c", "c"), Token::Expression.style());
    }

    #[test]
    fn non_ascii_text_keeps_its_cells_and_characters() {
        let text = "\u{65e5} {{ \u{540d}\u{524d} }} ok";
        assert_eq!(text_of(&line(text)), text);
        assert_eq!(
            style_of(text, "\u{540d}\u{524d}"),
            Token::Expression.style()
        );
        assert_eq!(style_of(text, "ok"), Token::Text.style());
        assert_eq!(text_of(&visible(text, 0, 2)), "日");
        assert_eq!(text_of(&visible(text, 1, 2)), "  ");
        assert_eq!(text_of(&visible(text, 3, 4)), "{{ ");
        assert_eq!(text_of(&visible(text, 0, 40)), text);
    }

    #[test]
    fn escaped_control_characters_stay_escaped() {
        let mut body = String::from("templates/a.jinja | 0644\n\nContents:\n");
        body.push_str("|{{ x }}");
        body.push_str(&ui::inline("\u{1b}\u{202e}"));
        body.push_str("|\n");
        let text = source(&body);
        let joined = text
            .lines
            .iter()
            .map(text_of)
            .collect::<Vec<_>>()
            .join("\n");
        assert!(joined.contains("|{{ x }}\\u{1b}\\u{202e}|"), "{joined}");
        assert!(!joined.contains('\u{1b}') && !joined.contains('\u{202e}'));
        assert_eq!(text.lines[0].spans[0].content, "templates/a.jinja | 0644");
        assert_eq!(text.lines[2].spans[0].content, "Contents:");
    }

    #[test]
    fn a_dense_full_size_line_keeps_its_visible_spans_bounded() {
        let text = "{{ a }}x".repeat(dort_core::generated::TEMPLATE_LIMIT / 7);
        assert!(text.len() > 64 * 1024 - 8);
        let shown = visible(&text, 0, 80);
        assert_eq!(shown.width(), 80);
        assert!(shown.spans.len() < 80, "{} spans", shown.spans.len());
        assert_eq!(text_of(&line(&text)), text);
    }

    #[test]
    fn narrow_windows_never_exceed_their_width() {
        let text = "{{ a }}text{% if b %}";
        for width in 0..24 {
            for left in 0..24 {
                let shown = visible(text, left, width);
                let used = shown.width();
                assert!(used <= width, "{left} {width} {used}");
                assert_eq!(used, text_of(&shown).width());
            }
        }
        assert_eq!(text_of(&visible("{{ name }}", 0, 0)), "");
        assert_eq!(text_of(&visible("{{ name }}", 3, 4)), "name");
        assert_eq!(text_of(&visible("{{ name }}", 0, 4)), "{{ n");
    }
}
