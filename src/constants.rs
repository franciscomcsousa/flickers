pub(crate) mod bit_mask {
    pub const BIT_7_MASK: u8 = 0b1000_0000;
    pub const BIT_6_MASK: u8 = 0b0100_0000;
    pub const BIT_5_MASK: u8 = 0b0010_0000;
    pub const BIT_4_MASK: u8 = 0b0001_0000;
    pub const BIT_3_MASK: u8 = 0b1000;
    pub const BIT_2_MASK: u8 = 0b0100;

    pub const INRPT_MASK: u8 = 0b0001_1111;
}

pub(crate) mod addresses {
    // Interrupts
    pub const IE_ADDRESS: u16 = 0xFFFF;
    pub const IF_ADDRESS: u16 = 0xFF0F;
    // Timer
    pub const DIV_ADDRESS: u16 = 0xFF04;
    pub const TIMA_ADDRESS: u16 = 0xFF05;
    pub const TMA_ADDRESS: u16 = 0xFF06;
    pub const TAC_ADDRESS: u16 = 0xFF07;
    // PPU
    pub const VRAM_START : u16 = 0x8000;
    pub const VRAM_END : u16 = 0x9FFF;
    pub const OAM_START : u16 = 0xFE00;
    pub const OAM_END : u16 = 0xFE9F;
    pub const VRAM_SIZE: usize = 0x2000;
    pub const OAM_SIZE : usize = 0xA0;

    pub const LCDC_ADDRESS: u16 = 0xFF40;
    pub const STAT_ADDRESS: u16 = 0xFF41;
    pub const SCY_ADDRESS: u16  = 0xFF42;
    pub const SCX_ADDRESS: u16 =  0xFF43;
    pub const LY_ADDRESS: u16   = 0xFF44;
    pub const LYC_ADDRESS: u16  = 0xFF45;
    pub const DMA_ADDRESS: u16  = 0xFF46;
    pub const BGP_ADDRESS: u16  = 0xFF47;
    pub const OBP0_ADDRESS: u16 = 0xFF48;
    pub const OBP1_ADDRESS: u16 = 0xFF49;
    pub const WY_ADDRESS: u16   = 0xFF4A;
    pub const WX_ADDRESS: u16   = 0xFF4B;
}
