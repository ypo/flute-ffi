use std::{os::raw::c_void, ptr::null_mut};

#[repr(C)]
pub struct CReceiverConfig {
    opaque: *mut c_void,
}

/// Create FLUTE Receiver configuration
///
/// # Returns
///
/// A raw pointer to a newly allocated `CReceiverConfig` struct.
///
#[no_mangle]
pub unsafe extern "C" fn c_receiver_config_new() -> *mut CReceiverConfig {
    let config = Box::into_raw(Box::new(flute::receiver::Config::default()));
    Box::into_raw(Box::new(CReceiverConfig {
        opaque: config as *mut c_void,
    }))
}

/// Destroy FLUTE Receiver configuration
///
/// This function deallocates the memory associated with a FLUTE Receiver configuration.
///
/// # Parameters
///
/// - `receiver`: A raw pointer to the `CReceiverConfig` struct to be destroyed.
///
#[no_mangle]
pub unsafe extern "C" fn c_receiver_config_destroy(receiver: *mut *mut CReceiverConfig) {
    let _ = Box::from_raw(*receiver);
    (*receiver) = null_mut();
}

#[no_mangle]
pub unsafe extern "C" fn c_receiver_config_set_max_objects_error(
    cendpoint: *mut CReceiverConfig,
    max: usize,
) {
    (*cendpoint).as_mut().max_objects_error = max;
}

#[no_mangle]
pub unsafe extern "C" fn c_receiver_config_get_max_objects_error(
    cendpoint: *mut CReceiverConfig,
) -> usize {
    (*cendpoint).as_ref().max_objects_error
}

#[no_mangle]
pub unsafe extern "C" fn c_receiver_config_set_session_timeout_ms(
    cendpoint: *mut CReceiverConfig,
    timeout: u64,
) {
    if timeout == 0 {
        (*cendpoint).as_mut().session_timeout = None;
    } else {
        (*cendpoint).as_mut().session_timeout = Some(std::time::Duration::from_millis(timeout));
    }
}

#[no_mangle]
pub unsafe extern "C" fn c_receiver_config_get_session_timeout_ms(
    cendpoint: *mut CReceiverConfig,
) -> u64 {
    (*cendpoint)
        .as_ref()
        .session_timeout
        .map(|timeout| timeout.as_millis() as u64)
        .unwrap_or(0)
}

#[no_mangle]
pub unsafe extern "C" fn c_receiver_config_set_object_timeout_ms(
    cendpoint: *mut CReceiverConfig,
    timeout: u64,
) {
    if timeout == 0 {
        (*cendpoint).as_mut().object_timeout = None;
    } else {
        (*cendpoint).as_mut().object_timeout = Some(std::time::Duration::from_millis(timeout));
    }
}

#[no_mangle]
pub unsafe extern "C" fn c_receiver_config_get_object_timeout_ms(
    cendpoint: *mut CReceiverConfig,
) -> u64 {
    (*cendpoint)
        .as_ref()
        .object_timeout
        .map(|timeout| timeout.as_millis() as u64)
        .unwrap_or(0)
}

#[no_mangle]
pub unsafe extern "C" fn c_receiver_config_set_object_max_cache_size(
    cendpoint: *mut CReceiverConfig,
    value: usize,
) {
    if value == 0 {
        (*cendpoint).as_mut().object_max_cache_size = None;
    } else {
        (*cendpoint).as_mut().object_max_cache_size = Some(value);
    }
}

#[no_mangle]
pub unsafe extern "C" fn c_receiver_config_get_object_max_cache_size(
    cendpoint: *mut CReceiverConfig,
) -> usize {
    (*cendpoint).as_ref().object_max_cache_size.unwrap_or(0)
}

#[no_mangle]
pub unsafe extern "C" fn c_receiver_config_set_enable_fdt_expiration_check(
    cendpoint: *mut CReceiverConfig,
    value: bool,
) {
    (*cendpoint).as_mut().enable_fdt_expiration_check = value;
}

#[no_mangle]
pub unsafe extern "C" fn c_receiver_config_get_enable_fdt_expiration_check(
    cendpoint: *mut CReceiverConfig,
) -> bool {
    (*cendpoint).as_ref().enable_fdt_expiration_check
}

#[no_mangle]
pub unsafe extern "C" fn c_receiver_config_set_object_receive_once(
    cendpoint: *mut CReceiverConfig,
    value: bool,
) {
    (*cendpoint).as_mut().object_receive_once = value;
}

#[no_mangle]
pub unsafe extern "C" fn c_receiver_config_get_object_receive_once(
    cendpoint: *mut CReceiverConfig,
) -> bool {
    (*cendpoint).as_ref().object_receive_once
}

impl CReceiverConfig {
    pub fn as_ref(&self) -> &flute::receiver::Config {
        unsafe {
            let ptr = self.opaque as *const flute::receiver::Config;
            &*ptr
        }
    }

    pub fn as_mut(&self) -> &mut flute::receiver::Config {
        unsafe {
            let ptr = self.opaque as *mut flute::receiver::Config;
            &mut *ptr
        }
    }
}

impl Drop for CReceiverConfig {
    fn drop(&mut self) {
        let _ = unsafe { Box::from_raw(self.opaque as *mut flute::receiver::Config) };
    }
}
