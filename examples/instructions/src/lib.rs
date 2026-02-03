pub mod callback;

use qbdi_rs::*;

use qbdi_rs::inst::InstPosition;

use core::ffi::c_char;
use core::ffi::c_void;

#[link(name = "QBDIPreload", kind = "static")]
extern "C" {
    pub fn __libc_start_main();
}

#[no_mangle]
pub extern "C" fn qbdipreload_on_start(main: *const c_void) -> QBDIPreloadError {
    println!("qbdipreload_on_start - Main addr is {:?}", main);
    QBDIPreloadError::NotHandled
}

#[no_mangle]
pub extern "C" fn qbdipreload_on_premain(
    gpr_ctx: *const c_void,
    fpu_ctx: *const c_void,
) -> QBDIPreloadError {
    println!(
        "qbdipreload_on_premain - gpr_ctx : {:?}, fpu_ctx: {:?}",
        gpr_ctx, fpu_ctx
    );
    QBDIPreloadError::NotHandled
}

#[no_mangle]
pub extern "C" fn qbdipreload_on_main(argc: u64, argv: *const c_char) -> QBDIPreloadError {
    println!("qbdipreload_on_main - argc : {}, argv: {:?}", argc, argv);
    QBDIPreloadError::NotHandled
}

#[no_mangle]
pub extern "C" fn qbdipreload_on_run(
    vm: VMInstanceRef,
    start: usize,
    stop: usize,
) -> QBDIPreloadError {
    println!("qbdipreload_on_run - start={}, stop={}", start, stop);

    unsafe {
        qbdi_addCodeCB(
            vm,
            InstPosition::PreInst,
            callback::on_instruction,
            std::ptr::null(),
            0,
        );

        qbdi_run(vm, start, stop);
    };

    QBDIPreloadError::NoError
}

#[no_mangle]
pub extern "C" fn qbdipreload_on_exit() -> QBDIPreloadError {
    println!("qbdipreload_on_exit");
    QBDIPreloadError::NoError
}
