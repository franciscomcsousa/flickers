# Flicke.rs

Flicke.rs is a minimal GameBoy emulator written in Rust. This is a personal project of mine that aims to learn and explore Rust's features. Any feedback is welcome.

## Current State

Other features of the emulator will most likely be added here, I just haven't figured them out yet :P.

### CPU

The fetch, decode and execute logic isconcluded, most logic is present in [cpu.rs](/src/cpu.rs).

Currently, [Blargg's tests cpu_instrs](https://github.com/retrio/gb-test-roms/tree/master/cpu_instrs) successfully pass as well as [instr_timming](https://github.com/retrio/gb-test-roms/tree/master/instr_timing). 

[Memory timings](https://github.com/retrio/gb-test-roms/tree/master/mem_timing) are not passing yet. This will be left for a later stage, as having a working PPU is more interesting than correcting the sub-intruction timmings of writes and reads.

#### Interrupts

Working fine.

#### Timers

Appear to be working fine, they were somewhat tested in [instr_timming](https://github.com/retrio/gb-test-roms/tree/master/instr_timing).

### PPU

Yet to implement

A test file using SDL2 bindings for Rust is present in [ppu.rs](/src/ppu.rs).

### Audio

Yet to implement

## Resources

Most of the information I got to develop this gameboy from [Pac Docs](https://gbdev.io/pandocs/).

Will also be using [Blargg's tests](https://github.com/retrio/gb-test-roms) to test the emulator's features.

[Gameboy doctor](https://github.com/robert/gameboy-doctor) is a really useful tool that compares a control output with the your output.
