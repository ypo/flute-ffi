use std::{
    ffi::CStr,
    os::raw::{self, c_void},
    ptr::null_mut,
};

use flute::core::UDPEndpoint;

#[repr(C)]
pub struct CUDPEndpoint {
    opaque: *mut c_void,
}

#[no_mangle]
pub unsafe extern "C" fn c_udp_endpoint_new(
    src: *const raw::c_char,
    dest: *const raw::c_char,
    port: u16,
) -> *mut CUDPEndpoint {
    let src = match src {
        _ if src == std::ptr::null() => None,
        _ => Some(CStr::from_ptr(src).to_string_lossy()),
    };
    let dest_str = CStr::from_ptr(dest).to_string_lossy();
    let endpoint = UDPEndpoint::new(src.map(|s| s.into_owned()), dest_str.into_owned(), port);
    Box::into_raw(Box::new(CUDPEndpoint::new(endpoint)))
}

#[no_mangle]
pub unsafe extern "C" fn c_udp_endpoint_destroy(cendpoint: *mut *mut CUDPEndpoint) {
    let _ = Box::from_raw(*cendpoint);
    (*cendpoint) = null_mut();
}

impl CUDPEndpoint {
    pub fn new(endpoint: UDPEndpoint) -> Self {
        CUDPEndpoint {
            opaque: Box::into_raw(Box::new(endpoint)) as *mut c_void,
        }
    }

    pub fn as_ref(&self) -> &UDPEndpoint {
        unsafe {
            let ptr = self.opaque as *const UDPEndpoint;
            &*ptr
        }
    }
}

impl Drop for CUDPEndpoint {
    fn drop(&mut self) {
        let _ = unsafe { Box::from_raw(self.opaque as *mut UDPEndpoint) };
    }
}
