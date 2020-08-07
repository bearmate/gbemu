use argh::FromArgs;
use minifb::{Window, WindowOptions};

use std::time::Instant;

#[derive(FromArgs)]
/// GameBoy (DMG-01) emulator
struct Arguments {
    /// boot rom
    #[argh(option, short = 'b')]
    boot_rom: String,

    /// game rom
    #[argh(option, short = 'g')]
    game_rom: Option<String>,

    /// fps limit
    #[argh(option, default = "60")]
    fps: usize,
}

fn main() {
    let args: Arguments = argh::from_env();

    let boot_rom = std::fs::File::open(args.boot_rom).unwrap();
    let _game_rom = args.game_rom.map(std::fs::File::open);

    let mut emulator = gbemu::GameBoyEmulator::new(boot_rom);

    const SCALING: usize = 4;
    let mut window = Window::new(
        "gbemu",
        160 * SCALING,
        144 * SCALING,
        WindowOptions::default(),
    )
    .unwrap();

    let mut t = Instant::now();
    let mut cycles = 0;

    while window.is_open() {
        cycles = emulator.cpu().step();

        // TODO: proper handling of frame updates
        if cycles >= gbemu::CYLCES_PER_FRAME {
            let gpu = emulator.gpu();
        }

        window.update();
    }
}
}
