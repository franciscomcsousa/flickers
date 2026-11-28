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
    pub const IE_ADDRESS: u16 = 0xFFFF;
    pub const IF_ADDRESS: u16 = 0xFF0F;
    pub const DIV_ADDRESS: u16 = 0xFF04;
    pub const TIMA_ADDRESS: u16 = 0xFF05;
    pub const TMA_ADDRESS: u16 = 0xFF06;
    pub const TAC_ADDRESS: u16 = 0xFF07;
}
