#[derive(Default)]
pub struct Cartridge;

impl Cartridge {
    pub fn read_fixed_rom_bank(&self, address: usize) -> u8 {
        todo!()
    }
    pub fn read_switchable_rom_bank(&self, address: usize) -> u8 {
        todo!()
    }
    pub fn read_ram_bank(&self, address: usize) -> u8 {
        todo!()
    }
    pub fn write_ram_bank(&mut self, address: usize, byte: u8) {
        todo!()
    }
}

// pub struct Cartridge {
//     dummy_data: [u8; 80],
// }

// impl Cartridge {
//     pub fn load_dummy<R: std::io::Read>(mut img: R) -> Self {
//         let mut dummy_data = [0u8; 80];
//         img.read_exact(&mut dummy_data).unwrap();
//         Cartridge { dummy_data }
//     }

//     pub unsafe fn read_byte(&self, address: u16) -> u8 {
//         let address = address - 0x100;
//         match address {
//             0..=79 => self.dummy_data[address as usize],
//             _ => 0,
//         }
//     }
//     pub unsafe fn write_byte(&mut self, address: u16, byte: u8) {
//         let address = address - 0x100;
//         match address {
//             0..=79 => self.dummy_data[address as usize] = byte,
//             _ => (),
//         }
//     }
// }
