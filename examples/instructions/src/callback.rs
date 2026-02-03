use qbdi_rs::fpr::FPRState;
use qbdi_rs::gpr::GPRState;
use qbdi_rs::inst::InstAnalysis;
use qbdi_rs::{qbdi_getInstAnalysis, QBDIVMAction};

use core::ffi::c_void;
use core::ffi::CStr;

pub extern "C" fn on_instruction(
    vm: *const c_void,
    _gpr_state: *const GPRState,
    _fpr_state: *const FPRState,
    _data: *const c_void,
) -> QBDIVMAction {
    unsafe {
        let inst_analysis: *const InstAnalysis = qbdi_getInstAnalysis(vm, 3);
        let slice = CStr::from_ptr((*inst_analysis).disassembly);
        println!("{:x} {}", (*inst_analysis).address, slice.to_str().unwrap());
    }
    QBDIVMAction::Continue
}
