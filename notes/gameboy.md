# Specs

|               |                               |
|:---           |                           ---:| 
| CPU           | 8-bit Sharp LR35902           |
| Clock         | `4.194304 MHz`                | 
| Work RAM      | `8 KB`                        |
| Video RAM     | `8 KB`                        |
| LCD           | `4.7x4.3 cm`                  |
| Resolution    | `160x144`                     |
| Sprites       | 40 per screen, 10 per line    |
| Palettes      | `1x4` BG, `2x3` OBJ           |
| Colors        | 4 grayshades                  |
| H-Sync        | `9.198 KHz`                   |
| V-Sync        | `59.73 Hz`                    |
| Sound         | 4 stereo channels             |
| Power         | `DC 6V`, `0.7W`               |

# Memory map

| Start     | End       | Size      | Description                   |
|       ---:|       ---:|       ---:|:---                           |
| `0x0000`  | `0x3FFF`  | `16 KB`   | ROM bank 00 (cartridge)       |
| `0x4000`  | `0x7FFF`  | `16 KB`   | ROM bank XX (cartridge)       |
| `0x8000`  | `0x9FFF`  | `8 KB`    | VRAM                          |
| `0xA000`  | `0xBFFF`  | `8 KB`    | External RAM (cartridge)      |
| `0xC000`  | `0xCFFF`  | `4 KB`    | WRAM bank 00                  |
| `0xD000`  | `0xDFFF`  | `4 KB`    | WRAM bank XX                  |
| `0xE000`  | `0xFDFF`  | `7 KB`    | Echo RAM (`0xC000-0xDDFF`)    |
| `0xFE00`  | `0xFE9F`  | `160 B`   | Sprite Attribute Table (OAM)  |
| `0xFEA0`  | `0xFEFF`  | `96 B`    | Not usable                    |
| `0xFF00`  | `0xFF7F`  | `128 B`   | I/O Registers                 |
| `0xFF80`  | `0xFFFE`  | `127 B`   | High RAM (HRAM)               |
| `0xFFFF`  | `0xFFFF`  | `1 B`     | Interrupt Enable Register (IE)|

# Video / PPU

## Registers

### `0xFF40`: LCD control register (`LCDC`)

* `LCDC.7`: LCD display enable
* `LCDC.6`: Window Tile Map Display Select
* `LCDC.5`: Window Display Enable
* `LCDC.4`: BG & Window Tile Data Select
* `LCDC.3`: BG Tile Map Display Select
* `LCDC.2`: OBJ Size
* `LCDC.1`: OBJ Display Enable
* `LCDC.0`: BG (/ Window Display / Priority)

### `0xFF41`: LCDC status register (`STAT`)

* `STAT.6`: `LYC=LY` Coincidence Interrupt
* `STAT.5`: Mode 2 OAM Interrupt
* `STAT.4`: Mode 1 V-Blank Interrupt
* `STAT.3`: Mode 0 H-Blank Interrupt
* `STAT.2`
