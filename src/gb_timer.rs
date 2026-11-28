use crate::constants::addresses::{self, DIV_ADDRESS, TAC_ADDRESS, TIMA_ADDRESS, TMA_ADDRESS};


#[derive(Debug)]
pub(crate) struct Timer {
    counter: u16,
    tima: u8,
    tma: u8,
    tac: u8,
}

impl Timer {
    pub fn new() -> Self {
        Timer {
            counter: 0xABCC, // power up sequence TODO
            tima: 0,
            tma: 0,
            tac: 0,
        }
    }

    pub fn read(&self, address: u16) -> u8 {
        match address {
            DIV_ADDRESS => {
                (self.counter >> 8) as u8
            },
            TIMA_ADDRESS => self.tima,
            TMA_ADDRESS => self.tma,
            TAC_ADDRESS => self.tac,
            _ => unreachable!(),
        }
    }

    pub fn write(&mut self, address: u16, value: u8) {

        match address {
            DIV_ADDRESS => {
                self.counter = 0;
            },
            TIMA_ADDRESS => {
                self.tima = value;
            },
            TMA_ADDRESS => {
                self.tma = value;
            },
            TAC_ADDRESS => {
                self.tac = value;
            },
            _ => unreachable!(),
        }
    }

    pub fn tick(&mut self, m_cycles: u8, mut iflag: u8) -> u8 {
        
        for _ in 0..m_cycles {

            let clock_select = self.tac & 0b11;
            let tima_enable = (self.tac & 0b100) != 0;

            let modulo : u16 = match clock_select {
                0b00 => 256,
                0b01 => 4,
                0b10 => 16,
                0b11 => 64,
                _ => unreachable!(),
            };

            let mut val: u8 = self.tima;
            let mut overflow: bool = false;
            
            if tima_enable && self.counter % modulo == 0 {
                (val, overflow) = self.tima.overflowing_add(1);
            }

            if overflow {
                self.tima = self.tma; 
                iflag = iflag | 0b100;
            } else {
                self.tima = val;
            }

            self.counter = self.counter.wrapping_add(1);
        }
        iflag
    }
}
