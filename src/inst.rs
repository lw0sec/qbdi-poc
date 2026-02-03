//use std::ffi::c_void;
use std::os::raw::c_char;

/* Position of the instruction callback
 */
#[repr(C)]
pub enum InstPosition {
    PreInst = 0,
    PostInst = 1,
}

/* Struct returned by the "qbdi_getInstAnalysis()"function
 */
#[repr(C)]
#[derive(Debug)]
pub struct InstAnalysis {
    pub mnemonic: *const c_char,
    pub address: usize,
    pub inst_size: u32,
    pub cpu_mode: u32,
    pub affect_control_flow: bool,
    pub is_branch: bool,
    pub is_call: bool,
    pub is_return: bool,
    pub is_compare: bool,
    pub is_predictable: bool,
    pub is_move_imm: bool,
    pub may_load: bool,
    pub may_store: bool,
    pub load_size: u32,
    pub store_size: u32,
    pub condition_type: u32,
    pub tmp: *const c_char,
    pub disassembly: *const c_char,
}
