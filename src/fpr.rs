use std::os::raw::c_char;

#[cfg(target_arch = "x86")]
#[repr(C)]
#[repr(align(16))]
#[derive(Clone)]
pub struct FPRState {
    fpu_control: FPUControlUnion,
    fpu_status: FPUControlUnion,
    pub ftw: u8,
    pub rsrv1: u8,
    pub fop: u16,
    pub ip: u32,
    pub cs: u16,
    pub rsrv2: u16,
    pub dp: u32,
    pub ds: u16,
    pub rsrv3: u16,
    pub mxcsr: u32,
    pub mxcsrmask: u32,
    pub stmm0: MMSTReg,
    pub stmm1: MMSTReg,
    pub stmm2: MMSTReg,
    pub stmm3: MMSTReg,
    pub stmm4: MMSTReg,
    pub stmm5: MMSTReg,
    pub stmm6: MMSTReg,
    pub stmm7: MMSTReg,
    pub xmm0: [c_char; 16usize],
    pub xmm1: [c_char; 16usize],
    pub xmm2: [c_char; 16usize],
    pub xmm3: [c_char; 16usize],
    pub xmm4: [c_char; 16usize],
    pub xmm5: [c_char; 16usize],
    pub xmm6: [c_char; 16usize],
    pub xmm7: [c_char; 16usize],
    pub reserved: [c_char; 224usize],
    pub ymm0: [c_char; 16usize],
    pub ymm1: [c_char; 16usize],
    pub ymm2: [c_char; 16usize],
    pub ymm3: [c_char; 16usize],
    pub ymm4: [c_char; 16usize],
    pub ymm5: [c_char; 16usize],
    pub ymm6: [c_char; 16usize],
    pub ymm7: [c_char; 16usize],
}

#[cfg(target_arch = "x86_64")]
#[repr(C)]
#[repr(align(16))]
#[derive(Clone)]
pub struct FPRState {
    fpu_control: FPUControlUnion,
    fpu_status: FPUControlUnion,
    pub ftw: u8,
    pub rsrv1: u8,
    pub fop: u16,
    pub ip: u32,
    pub cs: u16,
    pub rsrv2: u16,
    pub dp: u32,
    pub ds: u16,
    pub rsrv3: u16,
    pub mxcsr: u32,
    pub mxcsrmask: u32,
    pub stmm0: MMSTReg,
    pub stmm1: MMSTReg,
    pub stmm2: MMSTReg,
    pub stmm3: MMSTReg,
    pub stmm4: MMSTReg,
    pub stmm5: MMSTReg,
    pub stmm6: MMSTReg,
    pub stmm7: MMSTReg,
    pub xmm0: [c_char; 16usize],
    pub xmm1: [c_char; 16usize],
    pub xmm2: [c_char; 16usize],
    pub xmm3: [c_char; 16usize],
    pub xmm4: [c_char; 16usize],
    pub xmm5: [c_char; 16usize],
    pub xmm6: [c_char; 16usize],
    pub xmm7: [c_char; 16usize],
    pub xmm8: [c_char; 16usize],
    pub xmm9: [c_char; 16usize],
    pub xmm10: [c_char; 16usize],
    pub xmm11: [c_char; 16usize],
    pub xmm12: [c_char; 16usize],
    pub xmm13: [c_char; 16usize],
    pub xmm14: [c_char; 16usize],
    pub xmm15: [c_char; 16usize],
    pub reserved: [c_char; 96usize],
    pub ymm0: [c_char; 16usize],
    pub ymm1: [c_char; 16usize],
    pub ymm2: [c_char; 16usize],
    pub ymm3: [c_char; 16usize],
    pub ymm4: [c_char; 16usize],
    pub ymm5: [c_char; 16usize],
    pub ymm6: [c_char; 16usize],
    pub ymm7: [c_char; 16usize],
    pub ymm8: [c_char; 16usize],
    pub ymm9: [c_char; 16usize],
    pub ymm10: [c_char; 16usize],
    pub ymm11: [c_char; 16usize],
    pub ymm12: [c_char; 16usize],
    pub ymm13: [c_char; 16usize],
    pub ymm14: [c_char; 16usize],
    pub ymm15: [c_char; 16usize],
}

#[cfg(any(target_arch = "x86_64", target_arch = "x86"))]
#[repr(C)]
#[derive(Copy, Clone)]
union FPUControlUnion {
    pub fcw: FPControl,
    pub rfcw: u16,
}

#[cfg(any(target_arch = "x86_64", target_arch = "x86"))]
#[repr(C)]
#[derive(Copy, Clone)]
union FPUStatusUnion {
    pub fsw: FPStatus,
    pub rfsw: u16,
}

#[cfg(any(target_arch = "x86_64", target_arch = "x86"))]
#[repr(C)]
#[derive(Copy, Clone)]
pub struct FPControl {
    pub invalid: u16,
    pub denorm: u16,
    pub zdiv: u16,
    pub ovrfl: u16,
    pub undfl: u16,
    pub precis: u16,
    __pad0__: u16,
    pub pc: u16,
    pub rc: u16,
    __pad1__: u16,
    __pad2__: u16,
}

#[cfg(any(target_arch = "x86_64", target_arch = "x86"))]
#[repr(C)]
#[derive(Copy, Clone)]
pub struct FPStatus {
    pub invalid: u16,
    pub denorm: u16,
    pub zdiv: u16,
    pub ovrfl: u16,
    pub undfl: u16,
    pub precis: u16,
    pub stkflt: u16,
    pub errsum: u16,
    pub c0: u16,
    pub c1: u16,
    pub c2: u16,
    pub tos: u16,
    pub c3: u16,
    pub busy: u16,
}

#[cfg(any(target_arch = "x86_64", target_arch = "x86"))]
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct MMSTReg {
    pub reg: [c_char; 10usize],
    pub rsrv: [c_char; 6usize],
}

#[cfg(any(target_arch = "arm", target_arch = "aarch64"))]
const QBDI_NUM_FPR: usize = 32;

#[cfg(target_arch = "arm")]
#[repr(C)]
#[repr(align(8))]
#[derive(Clone)]
pub struct FPRState {
    pub vreg: FPRStateVReg,
    fpscr: usize,
}

#[cfg(target_arch = "arm")]
#[repr(C)]
#[repr(align(8))]
#[derive(Clone)]
pub struct FPRStateVReg {
    pub s: [f32; QBDI_NUM_FPR],
    pub d: [f64; QBDI_NUM_FPR],
    pub q: [[u8; 16]; QBDI_NUM_FPR / 2],
}

#[cfg(target_arch = "aarch64")]
#[repr(C)]
#[repr(align(8))]
#[derive(Clone)]
struct FPRState {
    pub v0: u128,
    pub v1: u128,
    pub v2: u128,
    pub v3: u128,
    pub v4: u128,
    pub v5: u128,
    pub v6: u128,
    pub v7: u128,
    pub v8: u128,
    pub v9: u128,
    pub v10: u128,
    pub v11: u128,
    pub v12: u128,
    pub v13: u128,
    pub v14: u128,
    pub v15: u128,
    pub v16: u128,
    pub v17: u128,
    pub v18: u128,
    pub v19: u128,
    pub v20: u128,
    pub v21: u128,
    pub v22: u128,
    pub v23: u128,
    pub v24: u128,
    pub v25: u128,
    pub v26: u128,
    pub v27: u128,
    pub v28: u128,
    pub v29: u128,
    pub v30: u128,
    pub v31: u128,

    pub fpcr: usize,
    pub fpsr: usize,
}
