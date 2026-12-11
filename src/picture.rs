use image::DynamicImage;
use image::imageops::FilterType;
use ratatui::{Frame, layout::Rect, style::Color};
use ratatui_image::{Resize, StatefulImage, picker::Picker, protocol::StatefulProtocol};
use terminal_graphics::raster::Raster;

pub struct Picture {
    source: DynamicImage,
    protocol: Option<(u64, StatefulProtocol)>,
    kitty: Raster,
}

pub struct Display<'a> {
    pub picker: &'a Picker,
    pub generation: u64,
    pub revision: u64,
}

impl Picture {
    pub fn new(source: DynamicImage) -> Self {
        Self {
            source,
            protocol: None,
            kitty: Raster::default(),
        }
    }

    pub fn fallback(&self, picker: &Picker) -> StatefulProtocol {
        fallback(picker, self.source.clone())
    }

    pub fn draw(
        &mut self,
        frame: &mut Frame,
        area: Rect,
        display: &Display<'_>,
        filter: FilterType,
    ) {
        if self.draw_kitty(frame, area, display) {
            return;
        }
        if self.protocol.as_ref().map(|(revision, _)| *revision) != Some(display.revision) {
            self.protocol = Some((display.revision, self.fallback(display.picker)));
        }
        let (_, protocol) = self.protocol.as_mut().expect("fallback was initialized");
        frame.render_stateful_widget(
            StatefulImage::default().resize(Resize::Fit(Some(filter))),
            area,
            protocol,
        );
    }

    pub fn draw_kitty(&mut self, frame: &mut Frame, area: Rect, display: &Display<'_>) -> bool {
        if display.picker.protocol_type() != ratatui_image::picker::ProtocolType::Kitty {
            self.kitty.clear();
            return false;
        }
        let cell = display.picker.font_size();
        let area = area.intersection(frame.area());
        self.kitty.render(
            &self.source,
            (area.width, area.height),
            (cell.width, cell.height),
            display.generation,
            |col, row, glyph, (red, green, blue)| {
                if let Some(cell) = frame.buffer_mut().cell_mut((area.x + col, area.y + row)) {
                    cell.set_symbol(glyph).set_fg(Color::Rgb(red, green, blue));
                }
            },
        );
        true
    }
}

fn fallback(picker: &Picker, source: DynamicImage) -> StatefulProtocol {
    use ratatui_image::picker::ProtocolType;
    use ratatui_image::protocol::{StatefulProtocolType, sixel::Sixel};

    if picker.protocol_type() == ProtocolType::Sixel && std::env::var_os("TMUX").is_some() {
        StatefulProtocol::new(
            source,
            picker.font_size(),
            None,
            StatefulProtocolType::Sixel(Sixel::default()),
        )
    } else {
        picker.new_resize_protocol(source)
    }
}
