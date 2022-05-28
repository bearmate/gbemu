pub struct Color;
pub struct Palette;
pub struct Priority;
pub struct Pixel;

pub struct Fifo;

impl Fifo {
    pub fn push(pixel: Pixel) {
        todo!()
    }
    pub fn pop(pixel: Pixel) {
        todo!()
    }
}

#[derive(Debug, Clone, Copy)]
pub enum TwoDotStep {
    FirstDot,
    SecondDot,
}

#[derive(Debug, Clone, Copy)]
pub enum PixelFetcherState {
    GetTile(TwoDotStep),
    GetTileDataLow(TwoDotStep),
    GetTileDataHigh(TwoDotStep),
    Sleep(TwoDotStep),
    Push,
}

pub struct PixelFetcher {
    state: PixelFetcherState,
}

impl PixelFetcher {
    pub fn dot(&mut self) {
        use PixelFetcherState::*;

        match self.state {
            GetTile(step) => self.get_tile(step),
            GetTileDataLow(step) => self.get_tile_data_low(step),
            GetTileDataHigh(step) => self.get_tile_data_high(step),
            Sleep(step) => self.sleep(step),
            Push => self.push(),
        }
    }

    fn get_tile(&mut self, step: TwoDotStep) {
        todo!()
    }
    fn get_tile_data_low(&mut self, step: TwoDotStep) {
        todo!()
    }
    fn get_tile_data_high(&mut self, step: TwoDotStep) {
        todo!()
    }
    fn sleep(&mut self, step: TwoDotStep) {
        todo!()
    }
    fn push(&mut self) {
        todo!()
    }
}
