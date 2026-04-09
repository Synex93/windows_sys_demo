#![no_std]

mod device;
mod strings;

#[cfg(not(test))]
extern crate wdk_panic;

#[cfg(not(test))]
use wdk_alloc::WdkAllocator;

#[cfg(not(test))]
#[global_allocator]
static GLOBAL_ALLOCATOR: WdkAllocator = WdkAllocator;

use wdk::{nt_success, println};
use wdk_sys::{NTSTATUS, PCUNICODE_STRING, PDRIVER_OBJECT, UNICODE_STRING};
extern "C" fn driver_exit(driver: PDRIVER_OBJECT) {
    let mut dos_name = unicode_string!("\\??\\demo");
    unsafe {
        device::exit(&mut dos_name, driver);
    }
    println!("Driver Exit Complete!");
}
// SAFETY: "DriverEntry" is the required symbol name for Windows driver entry points.
// No other function in this compilation unit exports this name, preventing symbol conflicts.
#[unsafe(export_name = "DriverEntry")] // WDF expects a symbol with the name DriverEntry
pub unsafe extern "system" fn driver_entry(
    driver: PDRIVER_OBJECT,
    _registry_path: PCUNICODE_STRING,
) -> NTSTATUS {
    (*driver).DriverUnload = Some(driver_exit);

    let mut dos_name = unicode_string!("\\??\\demo");
    let mut nt_name = unicode_string!("\\Device\\demo");

    let res = device::create(&mut nt_name, &mut dos_name, driver);
    if !nt_success(res) {
        return res;
    }

    println!("Hello world!");
    0
}
