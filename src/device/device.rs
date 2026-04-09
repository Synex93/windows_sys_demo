use ::core::ptr::null_mut;
use wdk::{nt_success, println};
use wdk_sys::ntddk::{IoCreateDevice, IoCreateSymbolicLink, IoDeleteDevice, IoDeleteSymbolicLink};
use wdk_sys::{
    FILE_DEVICE_SECURE_OPEN, FILE_DEVICE_UNKNOWN, NTSTATUS, PDEVICE_OBJECT, PDRIVER_OBJECT,
    STATUS_UNSUCCESSFUL, UNICODE_STRING,
};

pub unsafe fn create(
    nt_name: &mut UNICODE_STRING,
    dos_name: &mut UNICODE_STRING,
    driver: PDRIVER_OBJECT,
) -> NTSTATUS {
    let mut device_object: PDEVICE_OBJECT = null_mut();

    let res = IoCreateDevice(
        driver,
        0,
        nt_name,
        FILE_DEVICE_UNKNOWN,
        FILE_DEVICE_SECURE_OPEN,
        0,
        &mut device_object,
    );

    if !nt_success(res) {
        println!("Unable to create device via IoCreateDevice. Failed with code: {res}.");
        return res;
    }

    let res = IoCreateSymbolicLink(dos_name, nt_name);
    if res != 0 {
        println!("[-] Failed to create driver symbolic link. Error: {res}");
        // 清理已创建的设备
        IoDeleteDevice(device_object);
        return STATUS_UNSUCCESSFUL;
    }

    0
}

pub unsafe fn exit(dos_name: &mut UNICODE_STRING, driver: PDRIVER_OBJECT) {
    let status = IoDeleteSymbolicLink(dos_name);
    if status != 0 {
        println!("Failed to delete symbolic link: {status}");
    }

    if !(*driver).DeviceObject.is_null() {
        IoDeleteDevice((*driver).DeviceObject);
        println!("Device deleted.");
    }
}
