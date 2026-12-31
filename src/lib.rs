// cpu struct and functions

pub struct Cpu {
    registers: [u32; 32],
    pc: u32,
}

impl Cpu {
    pub fn new() -> Cpu {
        Cpu { registers: [0; 32], pc: 0 }
    }

    pub fn read(&self, addr: u32) -> u32 {
        assert!(addr < 32, "Address out of bounds, must be between 0 and 31.");
        self.registers[addr as usize]
    }

    pub fn write(&mut self, addr:u32, value:u32) {
        if addr == 0 {
            return
        }
        assert!(addr < 32, "Address out of bounds, must be between 0 and 31.");
        self.registers[addr as usize] = value;
    }

    pub fn pc(&self) -> u32 {
        self.pc
    }

    pub fn advance_pc(&mut self) {
        self.pc = self.pc.wrapping_add(4);
    }

    pub fn set_pc(&mut self, new_pc: u32) {
        self.pc = new_pc;
    }
}

impl Default for Cpu {
    fn default() -> Self {
        Self::new()
    }
}


// tests

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpu_initialized_correctly() {
        let cpu = Cpu::new();
        for i in cpu.registers {
            assert_eq!(i, 0);
        }
        assert_eq!(cpu.pc, 0);
    }

    #[test]
    fn cpu_write_and_read_correctly() {
        let mut cpu = Cpu::new();
        cpu.write(1, 0xDEAD_BEEF);
        assert_eq!(cpu.read(1), 0xDEAD_BEEF);
    }

    #[test]
    fn cpu_write_31() {
        let mut cpu = Cpu::new();
        cpu.write(31, 0xDEAD_BEEF);
        assert_eq!(cpu.read(31), 0xDEAD_BEEF);
    }

    #[test]
    fn cpu_zero_write_ignored() {
        let mut cpu = Cpu::new();
        cpu.write(0, 0xDEAD_BEEF);
        assert_eq!(cpu.read(0), 0);
    }

    #[test]
    #[should_panic(expected = "Address out of bounds, must be between 0 and 31.")]
    fn read_out_of_bounds() {
        let cpu = Cpu::new();
        cpu.read(32);
    }

    #[test]
    #[should_panic(expected = "Address out of bounds, must be between 0 and 31.")]
    fn write_out_of_bounds() {
        let mut cpu = Cpu::new();
        cpu.write(32, 0xDEAD_BEEF);
    }

    #[test]
    fn pc_read_and_write_correctly() {
        let mut cpu = Cpu::new();
        assert_eq!(cpu.pc(), 0);
        cpu.set_pc(0xFFFF_FFFF);
        assert_eq!(cpu.pc(), 0xFFFF_FFFF);
    }

    #[test]
    fn pc_advance_correctly() {
        let mut cpu = Cpu::new();
        cpu.advance_pc();
        assert_eq!(cpu.pc(), 4);
    }

    #[test]
    fn pc_overflow_correctly() {
        let mut cpu = Cpu::new();
        cpu.set_pc(0xFFFF_FFFF);
        cpu.advance_pc();
        assert_eq!(cpu.pc(), 0x0000_0003);
    }

}