use crate::fpr::FPRState;
use crate::gpr::GPRState;
use crate::{QBDIVMAction, VMState};

use std::ffi::c_void;

/* Type of the vm callback used in the "qbdi_addVMEventCB()" function
 */
pub type VMCallback = extern "C" fn(
    vm_instance: *const c_void,
    vm_state: *const VMState,
    gpr_state: *const GPRState,
    fpr_state: *const FPRState,
    data: *mut c_void,
) -> QBDIVMAction;

/* Type of the instruction callback used in the "qbdi_addCodeCB()" function
 */
pub type InstCallback = extern "C" fn(
    vm_instance: *const c_void,
    gpr_state: *const GPRState,
    fpr_state: *const FPRState,
    data: *const c_void,
) -> QBDIVMAction;
