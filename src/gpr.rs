#[cfg(target_arch = "x86")]
#[repr(C)]
#[repr(align(4))]
#[derive(Debug, Clone)]
pub struct GPRState {
    pub eax: usize,
    pub ebx: usize,
    pub ecx: usize,
    pub edx: usize,
    pub esi: usize,
    pub edi: usize,
    pub ebp: usize,
    pub esp: usize,
    pub eip: usize,
    pub eflags: usize,
}

#[cfg(target_arch = "x86_64")]
#[repr(C)]
#[repr(align(8))]
#[derive(Debug, Clone)]
pub struct GPRState {
    pub rax: usize,
    pub rbx: usize,
    pub rcx: usize,
    pub rdx: usize,
    pub rsi: usize,
    pub rdi: usize,
    pub r8: usize,
    pub r9: usize,
    pub r10: usize,
    pub r11: usize,
    pub r12: usize,
    pub r13: usize,
    pub r14: usize,
    pub r15: usize,
    pub rbp: usize,
    pub rsp: usize,
    pub rip: usize,
    pub eflags: usize,
    pub fs: usize,
    pub gs: usize,
}

#[cfg(target_arch = "arm")]
#[repr(C)]
#[repr(align(4))]
#[derive(Debug, Clone)]
pub struct GPRState {
    pub r0: usize,
    pub r1: usize,
    pub r2: usize,
    pub r3: usize,
    pub r4: usize,
    pub r5: usize,
    pub r6: usize,
    pub r7: usize,
    pub r8: usize,
    pub r9: usize,
    pub r10: usize,
    pub r11: usize,
    pub r12: usize,
    pub sp: usize,
    pub lr: usize,
    pub pc: usize,
    pub cpsr: usize,
    pub local_monitor: LocalMonitor,
}

#[cfg(target_arch = "aarch64")]
#[repr(C)]
#[repr(align(4))]
#[derive(Debug, Clone)]
pub struct GPRState {
    pub x0: usize,
    pub x1: usize,
    pub x2: usize,
    pub x3: usize,
    pub x4: usize,
    pub x5: usize,
    pub x6: usize,
    pub x7: usize,
    pub x8: usize,
    pub x9: usize,
    pub x10: usize,
    pub x11: usize,
    pub x12: usize,
    pub x13: usize,
    pub x14: usize,
    pub x15: usize,
    pub x16: usize,
    pub x17: usize,
    pub x18: usize,
    pub x19: usize,
    pub x20: usize,
    pub x21: usize,
    pub x22: usize,
    pub x23: usize,
    pub x24: usize,
    pub x25: usize,
    pub x26: usize,
    pub x27: usize,
    pub x28: usize,
    pub x29: usize,
    pub lr: usize,
    pub sp: usize,
    pub nzcv: usize,
    pub pc: usize,

    pub local_monitor: LocalMonitor,
}

#[cfg(target_arch = "arm")]
#[repr(C)]
#[repr(align(4))]
#[derive(Debug, Clone)]
pub struct LocalMonitor {
    pub addr: usize,
    pub enable: usize,
}

#[cfg(target_arch = "aarch64")]
#[repr(C)]
#[repr(align(8))]
#[derive(Debug, Clone)]
pub struct LocalMonitor {
    pub addr: usize,
    pub enable: usize,
}
