use core::ffi::c_void;
use std::os::raw::c_char;

#[link(name = "QBDI")]
extern "C" {
    /* Get an array of module name
     */
    pub fn qbdi_getModuleNames(size: *mut usize) -> *const c_char;

    /*  Get current process memory maps
     */
    pub fn qbdi_getCurrentProcessMaps(full_path: bool, size: *mut usize) -> *const c_void;
}

/* Struct returned by the "qbdi_getCurrentProcessMaps()" function
*/
#[repr(C)]
pub struct MemoryMap {
    pub start: usize,
    pub end: usize,
    pub permission: u8,
    pub name: *const c_char,
}

#[repr(C)]
pub enum MemoryAccessType {
    QbdiMemoryRead = 1,
    QbdiMemoryWrite = 2,
    QbdiMemoryReadWrite = 3,
}
