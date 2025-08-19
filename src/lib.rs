mod receiver;
mod sender;
mod udpendpoint;
mod oti;

use std::{ffi::CString, os::raw, time::UNIX_EPOCH};

pub use self::udpendpoint::*;

#[no_mangle]
pub unsafe extern "C" fn c_logger_init() {
    env_logger::builder().try_init().ok();
}

#[no_mangle]
pub unsafe extern "C" fn c_str_destroy(str: *mut raw::c_char) {
    let _ = CString::from_raw(str);
}

#[no_mangle]
pub unsafe extern "C" fn c_now() -> u64 {
    UNIX_EPOCH.elapsed().unwrap().as_millis() as u64
}
