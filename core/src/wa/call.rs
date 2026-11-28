//! Calling into the generated WA functions (wagen.rs): their registers, their stack (in WA's
//! memory), and `gen_call` for Rust code that calls one.

use super::{Gap, Wa};

/// The registers of the transliterated WA functions (wagen.rs)
#[derive(Clone, Copy, Default, Debug)]
pub struct Regs {
    pub eax: u32,
    pub ebx: u32,
    pub ecx: u32,
    pub edx: u32,
    pub esi: u32,
    pub edi: u32,
    pub ebp: u32,
    pub esp: u32,
}

/// Their stack (64 KiB below 0x3F01_0000, mapped on first use)
const GEN_STACK: u32 = 0x3F00_0000;

impl Wa {
    /// A transliterated WA function (wagen.rs) called with registers `r` and stack arguments;
    /// its EAX
    pub fn gen_call(&mut self, a: u32, mut r: Regs, args: &[u32]) -> Result<u32, Gap> {
        if self.gen_sp == 0 {
            self.m.map_words(GEN_STACK, &vec![0; 0x4000]);
            self.gen_sp = GEN_STACK + 0x1_0000;
        }
        let mut esp = self.gen_sp;
        for &v in args.iter().rev() {
            esp -= 4;
            self.m.w32(esp, v);
        }
        // the return address
        esp -= 4;
        self.m.w32(esp, 0);
        r.esp = esp;
        self.gen_dispatch(a, &mut r)?;
        Ok(r.eax)
    }
}
