use crate::{constants::addresses::{self, BGP_ADDRESS, DMA_ADDRESS, LCDC_ADDRESS, LY_ADDRESS, LYC_ADDRESS, OAM_END, OAM_SIZE, OAM_START, OBP0_ADDRESS, OBP1_ADDRESS, SCX_ADDRESS, SCY_ADDRESS, STAT_ADDRESS, VRAM_END, VRAM_SIZE, VRAM_START, WX_ADDRESS, WY_ADDRESS}, screen::Screen};

pub(crate) struct Ppu {
    screen: Screen,
    registers: PpuIoRegisters,
    vram : [u8; VRAM_SIZE as usize],
    oam : [u8; OAM_SIZE as usize],
}

impl Ppu {
    pub fn new() -> Self {
        Ppu { 
            screen: Screen::new(),
            registers: PpuIoRegisters::new(),
            vram: [0; VRAM_SIZE as usize],
            oam: [0; OAM_SIZE as usize],
        }
    }

    pub fn read_vram(&self, address: u16) -> u8 {
        match address {
            VRAM_START..=VRAM_END => {
                self.vram[(address - VRAM_START) as usize]
            },
            _ => unreachable!(),
        }
    }

    pub fn read_oam(&self, address: u16) -> u8 {
        match address {
            OAM_START..=OAM_END => {
                self.oam[(address - OAM_START) as usize]
            },
            _ => unreachable!(),
        }
    }

    pub fn read_register(&self, address: u16) -> u8 {
        match address {
            LCDC_ADDRESS => self.registers.lcdc,
            STAT_ADDRESS => self.registers.stat,
            SCY_ADDRESS => self.registers.scy,
            SCX_ADDRESS => self.registers.scx,
            LY_ADDRESS => self.registers.ly,
            LYC_ADDRESS => self.registers.lyc,
            DMA_ADDRESS => self.registers.dma,
            BGP_ADDRESS => self.registers.bgp,
            OBP0_ADDRESS => self.registers.obp0,
            OBP1_ADDRESS => self.registers.obp1,
            WY_ADDRESS => self.registers.wy,
            WX_ADDRESS => self.registers.wx,
            _ => unreachable!(),
        }
    }

    pub fn write_vram(&mut self, address: u16, value: u8) {
        match address {
            VRAM_START..=VRAM_END => {
                self.vram[(address - VRAM_START) as usize] = value;
            },
            _ => unreachable!(),
        }
    }

    pub fn write_oam(&mut self, address: u16, value: u8) {
        match address {
            OAM_START..=OAM_END => {
                self.oam[(address - OAM_START) as usize] = value;
            },
            _ => unreachable!(),
        }
    }

    pub fn write_register(&mut self, address: u16, value: u8) {
        match address {
            LCDC_ADDRESS => self.registers.lcdc = value,
            STAT_ADDRESS => self.registers.stat = value,
            SCY_ADDRESS => self.registers.scy = value,
            SCX_ADDRESS => self.registers.scx = value,
            LY_ADDRESS => (),
            LYC_ADDRESS => self.registers.lyc = value,
            DMA_ADDRESS => self.registers.dma = value,
            BGP_ADDRESS => self.registers.bgp = value,
            OBP0_ADDRESS => self.registers.obp0 = value,
            OBP1_ADDRESS => self.registers.obp1 = value,
            WY_ADDRESS => self.registers.wy = value,
            WX_ADDRESS => self.registers.wx = value,
            _ => unreachable!(),
        }
    }
}

struct PpuIoRegisters {
    lcdc : u8,
    stat : u8,
    scy : u8,
    scx : u8,
    ly : u8,
    lyc : u8,
    dma : u8,
    bgp : u8,
    obp0 : u8,
    obp1 : u8,
    wy : u8,
    wx : u8,
}

impl PpuIoRegisters {

    pub fn new() -> Self {
        PpuIoRegisters { 
            lcdc: 0, 
            stat: 0, 
            scy: 0, 
            scx: 0, 
            ly: 0, 
            lyc: 0, 
            dma: 0, 
            bgp: 0, 
            obp0: 0, 
            obp1: 0, 
            wy: 0, 
            wx: 0 
        }
    }
}
