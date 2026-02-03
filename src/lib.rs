pub mod cb;
pub mod fpr;
pub mod gpr;
pub mod inst;
pub mod mem;

use cb::{InstCallback, VMCallback};
use fpr::FPRState;
use gpr::GPRState;

use inst::{InstAnalysis, InstPosition};
use mem::MemoryAccessType;

use std::ffi::c_void;
//use std::ffi::CStr;
use std::os::raw::c_char;

pub type VMInstanceRef = *const c_void;

#[repr(C)]
pub struct VMState {
    pub event: usize,
    pub bb_start: usize,
    pub bb_end: usize,
    pub seq_start: usize,
    pub seq_end: usize,
    pub last_signal: usize,
}

/* QBDI VM action used as return value in callbacks
 */
#[repr(C)]
pub enum QBDIVMAction {
    Continue = 0,
    SkipInst = 1,
    SkipPatch = 2,
    BreakToVM = 3,
    Stop = 4,
}

pub const QBDI_NO_OPT: Options = 0;
pub const QBDI_OPT_DISABLE_FPR: Options = 1;
pub const QBDI_OPT_DISABLE_OPTIONAL_FPR: Options = 2;
pub const QBDI_OPT_ATT_SYNTAX: Options = 16777216;
pub const QBDI_OPT_ENABLE_FS_GS: Options = 33554432;
pub type Options = u32;

#[link(name = "QBDI")]
extern "C" {

    pub fn qbdi_initVM(
        vm: *mut VMInstanceRef,
        cpu: *const c_char,
        mattrs: *mut *const c_char,
        opts: Options,
    );
    pub fn qbdi_terminateVM(instance: VMInstanceRef);

    pub fn qbdi_getOptions(instance: VMInstanceRef) -> Options;
    pub fn qbdi_setOptions(instance: VMInstanceRef, options: Options);

    pub fn qbdi_getGPRState(vm: VMInstanceRef) -> *mut GPRState;
    pub fn qbdi_setGPRState(vm: VMInstanceRef, gpr_state: *mut GPRState);

    pub fn qbdi_getFPRState(vm: VMInstanceRef) -> *mut FPRState;
    pub fn qbdi_setFPRState(vm: VMInstanceRef, fpr_state: *mut FPRState);

    /* Instrumentation range
     */
    pub fn qbdi_addInstrumentedRange(vm: VMInstanceRef, start: usize, end: usize);
    pub fn qbdi_addInstrumentedModule(vm: VMInstanceRef, name: *const c_char) -> bool;
    pub fn qbdi_addInstrumentedModuleFromAddr(vm: VMInstanceRef, addr: usize) -> bool;
    pub fn qbdi_instrumentAllExecutableMaps(vm: VMInstanceRef) -> bool;

    pub fn qbdi_removeInstrumentedRange(vm: VMInstanceRef, start: usize, end: usize);
    pub fn qbdi_removeInstrumentedModule(vm: VMInstanceRef, name: *const c_char) -> bool;
    pub fn qbdi_removeInstrumentedModuleFromAddr(vm: VMInstanceRef, addr: usize) -> bool;
    pub fn qbdi_removeAllInstrumentedRanges(vm: VMInstanceRef) -> bool;

    /*  Run qbdi
     */
    pub fn qbdi_run(vm_instance: *const c_void, start: usize, stop: usize);

    /* Call a function with parameters
     */
    pub fn qbdi_callA(
        vm: VMInstanceRef,
        ret: *mut usize,
        function: usize,
        arg_num: u32,
        args: *const c_void,
    );

    /* Add instruction callback
     */
    pub fn qbdi_addCodeCB(
        vm_instance: VMInstanceRef,
        position: InstPosition,
        callback: InstCallback,
        data: *const c_void,
        priority: u64,
    ) -> u32;

    /* Add instruction callback for a specific address
     */
    pub fn qbdi_addCodeAddrCB(
        vm_instance: VMInstanceRef,
        addr: usize,
        position: InstPosition,
        callback: InstCallback,
        data: *const c_void,
        priority: u64,
    ) -> u32;

    /* Add instruction callback for a specific range
     */
    pub fn qbdi_addCodeRangeCB(
        vm_instance: VMInstanceRef,
        start: usize,
        end: usize,
        position: InstPosition,
        callback: InstCallback,
        data: *const c_void,
        priority: u64,
    ) -> u32;

    /* Add instruction callback if same mnemonic
     */
    pub fn qbdi_addMnemonicCB(
        vm_instance: VMInstanceRef,
        mnemonic: *const c_char,
        position: InstPosition,
        callback: InstCallback,
        data: *const c_void,
        priority: u64,
    ) -> u32;

    /* Add vm event callback
     */
    pub fn qbdi_addVMEventCB(
        vm: *const c_void,
        event_mask: usize,
        callback: VMCallback,
        data: *const c_void,
    );

    /* Memory access callbacks
     */
    pub fn qbdi_addMemAccessCB(
        vm: VMInstanceRef,
        access_type: MemoryAccessType,
        callback: InstCallback,
        data: *const c_void,
        priority: u64,
    ) -> u32;

    pub fn qbdi_addMemAddrCB(
        vm: VMInstanceRef,
        address: usize,
        access_type: MemoryAccessType,
        callback: InstCallback,
        data: *const c_void,
    ) -> u32;

    pub fn qbdi_addMemRangeCB(
        vm: VMInstanceRef,
        start: usize,
        end: usize,
        access_type: MemoryAccessType,
        callback: InstCallback,
        data: *const c_void,
    ) -> u32;

    /* Memory access information
     */
    pub fn qbdi_getInstMemoryAccess(vm: VMInstanceRef, size: *mut usize) -> *const c_void;
    pub fn qbdi_getBBMemoryAccess(vm: VMInstanceRef, size: *mut usize) -> *const c_void;
    pub fn qbdi_recordMemoryAccess(vm: VMInstanceRef, access_type: MemoryAccessType) -> bool;

    /* Request analysis of the instruction at current address
     */
    pub fn qbdi_getInstAnalysis(
        vm_instance: *const c_void,
        analysis_type: u64,
    ) -> *const InstAnalysis;

    pub fn qbdi_clearAllCache(vm_instance: *const c_void);
}

#[repr(C)]
pub enum QBDIPreloadError {
    NoError = 0,
    NotHandled = 1,
    StartupFailed = 2,
}
