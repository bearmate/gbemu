pub enum Tick {}

pub trait ProcessingUnit {
    fn tick(&mut self) -> Tick;
}
