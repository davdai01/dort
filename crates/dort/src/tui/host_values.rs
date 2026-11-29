use super::{app::App, components as ui, input::Wheel};
use dort_core::generated::{HostValue, HostValueText};
use ratatui::{
    Frame,
    layout::Rect,
    text::{Line, Text},
};
use ui::{
    design::Tone,
    reader::{ReviewScroll, ReviewStage, field},
};

/// Read-only list of the six host values for this machine.
pub struct Page {
    document: Text<'static>,
    pub scroll: ReviewScroll,
}

impl Page {
    pub fn new(values: &[HostValue]) -> Self {
        let mut lines = vec![
            Line::styled(
                "Read from this computer when you opened this page. Nothing needs enabling.",
                ui::muted(),
            ),
            Line::default(),
        ];
        for value in values {
            let name = value.input.qualified();
            match &value.text {
                HostValueText::Value(text) => lines.push(field(&name, text, Tone::Neutral)),
                HostValueText::Unreadable(reason) => {
                    lines.push(field(&name, reason, Tone::Attention))
                }
            }
        }
        lines.extend([
            Line::default(),
            Line::styled("Templates read these as {{ host.os }}.", ui::muted()),
        ]);
        Self {
            document: Text::from(lines),
            scroll: ReviewScroll::default(),
        }
    }

    pub fn draw(&self, frame: &mut Frame, area: Rect, app: &App) {
        ui::reader::Reader::new(&app.hits)
            .with_wheel(Wheel::Overlay)
            .review(
                frame,
                area,
                None,
                &self.document,
                ReviewStage::HostValues,
                &self.scroll,
            );
    }
}
