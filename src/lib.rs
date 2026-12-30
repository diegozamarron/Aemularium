pub struct Cpu {
    registers: [u32; 32],
    pc: u32,
}

impl Cpu {
    pub fn new() -> Cpu {
        Cpu { registers: [0; 32], pc: 0 }
    }
}

impl Default for Cpu {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpu_initialized_correctly() {
        let cpu = Cpu::new();
        for i in 0..32 {
            assert_eq!(cpu.registers[i], 0);
        }
        assert_eq!(cpu.pc, 0);
    }
}