pub mod pixel;

pub struct Ppu;

pub enum Event {
    None,
}

pub enum Mode {
    HorizontalBlank, // 87-204 dots
    VerticalBlank,   // 4560 dots / 10 scanlines
    OamScan,         // 80 dots
    DrawingPixels,   // 172-289 dots
}

impl Ppu {
    pub fn run() -> Event {
        todo!()
    }
}
