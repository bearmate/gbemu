pub mod cpu;

pub struct MemoryBus;

impl MemoryBus {
    /// Takes 1 clock cycle
    pub async fn read(&self, _address: u16) -> u8 {
        clock::tick().await;
        todo!()
    }
    /// Takes 1 clock cycle
    pub async fn write(&self, _address: u16, _byte: u8) {
        clock::tick().await;
        todo!()
    }

    /// Takes 2 clock cycles
    pub async fn read_u16(&self, address: u16) -> u16 {
        let lsb = self.read(address).await;
        let msb = self.read(address + 1).await;
        ((msb as u16) << 8) | ((lsb as u16) << 0)
    }
    /// Takes 2 clock cycles
    pub async fn write_u16(&self, address: u16, value: u16) {
        let lsb = ((value >> 0) & 0xFF) as u8;
        let msb = ((value >> 8) & 0xFF) as u8;
        self.write(address, lsb).await;
        self.write(address + 1, msb).await;
    }
}

pub trait Emulator {
    type Event;
    type Error;

    fn tick(&mut self, bus: &MemoryBus) -> Result<Option<Self::Event>, Self::Error>;
}

#[derive(Debug)]
pub enum Event {}

#[derive(Debug)]
pub enum Error {}

pub(crate) mod clock {
    pub(crate) async fn tick() {
        futures::pending!()
    }
}
