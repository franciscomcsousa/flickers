use std::{error::Error, fs, path::Path};

use crate::gb_timer::Timer;
use crate::constants::addresses::*;
use crate::ppu::Ppu;

pub(crate) struct MemoryBus {
    address_space: [u8; 0x10000],
    timer: Timer,
    ppu: Ppu,
}

impl MemoryBus {
    pub fn new() -> Self {
        MemoryBus {
            address_space: [0; 0x10000],
            timer: Timer::new(),
            ppu: Ppu::new(),
        }
    }

    pub fn load_rom(&mut self, path: &Path) -> Result<(), Box<dyn Error>> {
        let rom = fs::read(path)?;
        let rom_len = rom.len();

        if rom_len > 0x8000 {
            return Err(format!(
                "ROM size too big ({} bytes long, maximum size 32768 bytes). ROM path: {}",
                rom_len,
                path.display()
            )
            .into());
        }

        self.address_space[..rom_len].copy_from_slice(&rom);

        Ok(())
    }

    pub fn write(&mut self, address: u16, value: u8) {
        match address {
            // NOTE - temporary serial port
            0xFF02 if value == 0x81 => {
                eprint!("{}", self.address_space[0xFF01] as char);
                use std::io::Write;
                std::io::stdout().flush().unwrap();
            }
            DIV_ADDRESS..=TAC_ADDRESS => self.timer.write(address, value),
            LCDC_ADDRESS..=WX_ADDRESS => self.ppu.write_register(address, value),
            VRAM_START..=VRAM_END => self.ppu.write_vram(address, value),
            OAM_START..=OAM_END => self.ppu.write_oam(address, value),
            // TODO - this should be split across domains
            _ => {
                self.address_space[address as usize] = value;
            }
        }
        // TODO - check for forbidden addresses
    }

    pub fn read(&self, address: u16) -> u8 {
        // TODO - check for forbidden reads perhaps
        match address {
            0xFF44 => 0x90, // TODO - hardcoded for gameboy doctor while PPU not finished
            DIV_ADDRESS..=TAC_ADDRESS => self.timer.read(address),
            LCDC_ADDRESS..=WX_ADDRESS => self.ppu.read_register(address),
            VRAM_START..=VRAM_END => self.ppu.read_vram(address),
            OAM_START..=OAM_END => self.ppu.read_oam(address),
            _ => self.address_space[address as usize]
        }
    }

    pub fn tick(&mut self, m_cycles: u8) {
        let iflag = self.read(IF_ADDRESS);
        let new_flag = self.timer.tick(m_cycles, iflag);
        self.write(IF_ADDRESS, new_flag);
    }
}
