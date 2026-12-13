use ratatui::style::{Color, Modifier, Style};

use crate::model::Status;

#[derive(Clone, Copy)]
pub(crate) enum Appearance {
    Color,
    Mono,
}

#[derive(Clone, Copy)]
pub(crate) enum Role {
    Value,
    Note,
    Rule,
    Brand,
    Heading,
    Label,
    Focus,
    Selected,
    Primary,
    Success,
    Warning,
    Blocker,
}

impl Role {
    pub(crate) fn status(status: Status) -> Self {
        match status {
            Status::Ready => Self::Value,
            Status::Blocked { .. } => Self::Blocker,
            Status::Finished => Self::Success,
        }
    }
}

impl Appearance {
    pub(crate) fn style(self, role: Role) -> Style {
        use Role::*;
        let bold = Modifier::BOLD;
        let style = Style::default();
        match self {
            Self::Mono => {
                let modifier = match role {
                    Heading | Focus => bold | Modifier::UNDERLINED,
                    Selected | Primary => bold | Modifier::REVERSED,
                    Brand | Label | Success | Warning | Blocker => bold,
                    Value | Note | Rule => Modifier::empty(),
                };
                style.add_modifier(modifier)
            }
            Self::Color => {
                let ink = Color::Rgb(243, 247, 252);
                let quiet = Color::Rgb(145, 153, 163);
                let sky = Color::Rgb(145, 202, 255);
                let teal = Color::Rgb(112, 228, 206);
                let style = style.bg(Color::Rgb(16, 25, 35));
                match role {
                    Value => style.fg(ink),
                    Note => style.fg(quiet),
                    Rule => style.fg(Color::Rgb(79, 98, 112)),
                    Brand => style.fg(teal).add_modifier(bold),
                    Heading => style.fg(sky).add_modifier(bold),
                    Focus => style.fg(sky).add_modifier(bold | Modifier::UNDERLINED),
                    Label => style.fg(Color::Rgb(132, 168, 197)).add_modifier(bold),
                    Selected => style.fg(ink).bg(Color::Rgb(30, 59, 81)).add_modifier(bold),
                    Primary => style.fg(Color::Rgb(12, 34, 37)).bg(teal).add_modifier(bold),
                    Success => style.fg(Color::Rgb(169, 223, 153)).add_modifier(bold),
                    Warning => style.fg(Color::Rgb(246, 197, 117)).add_modifier(bold),
                    Blocker => style.fg(Color::Rgb(255, 150, 149)).add_modifier(bold),
                }
            }
        }
    }
}
