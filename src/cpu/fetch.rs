use std::{cell::Cell, rc::Rc};

use crate::MemoryBus;

pub struct Fetcher {
    bus: Rc<MemoryBus>,
    address: u16,
    len: Cell<u16>,
}

impl Fetcher {
    pub fn new(bus: Rc<MemoryBus>, address: u16) -> Fetcher {
        Fetcher {
            bus,
            address,
            len: Cell::new(0),
        }
    }

    fn address(&self, incr: u16) -> u16 {
        self.address + self.len.replace(self.len.get().wrapping_add(incr))
    }

    /// Takes 4 clock cycle
    pub async fn fetch_u8(&self) -> u8 {
        self.bus.read(self.address(1)).await
    }

    /// Takes 8 clock cycles
    pub async fn fetch_u16(&self) -> u16 {
        self.bus.read_u16(self.address(2)).await
    }

    /// Takes 4 clock cycles
    pub async fn fetch_i8(&self) -> i8 {
        let byte = self.fetch_u8().await;
        unsafe { std::mem::transmute(byte) }
    }

    pub fn len(&self) -> usize {
        self.len.get() as usize
    }
}
