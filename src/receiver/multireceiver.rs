use std::{
    os::raw::{self, c_void},
    ptr::null_mut,
};

use flute::receiver::MultiReceiver;

use crate::CUDPEndpoint;

use super::{config::CReceiverConfig, objectwriterbuilder::CObjectWriterBuilder};

#[repr(C)]
pub struct CMultiReceiver {
    opaque: *mut c_void,
}

impl Drop for CMultiReceiver {
    fn drop(&mut self) {
        let _ = unsafe { Box::from_raw(self.opaque as *mut MultiReceiver) };
    }
}

impl CMultiReceiver {
    fn as_ref(&self) -> &MultiReceiver {
        unsafe {
            let ptr = self.opaque as *const MultiReceiver;
            &*ptr
        }
    }

    fn as_mut(&mut self) -> &mut MultiReceiver {
        unsafe {
            let ptr = self.opaque as *mut MultiReceiver;
            &mut *ptr
        }
    }
}

/// Creates a new `MultiReceiver` instance, which allows receiving multiple interlaced FLUTE sessions.
///
/// # Arguments
///
/// * `writer` - Responsible for writing objects to their final destination.
/// * `config` - Configuration of the FLUTE `Receiver`. If `None`, default `Config` will be used.
/// * `enable_tsi_filtering` - Enable TSI filter mechanism.
///
/// # Returns
///
/// A raw pointer to a new `CMultiReceiver` instance.
///
#[no_mangle]
pub unsafe extern "C" fn c_multi_receiver_new(
    writer: &CObjectWriterBuilder,
    config: &CReceiverConfig,
    enable_tsi_filtering: bool,
) -> *mut CMultiReceiver {
    let receiver = Box::into_raw(Box::new(MultiReceiver::new(
        writer.builder(),
        Some(config.as_ref().clone()),
        enable_tsi_filtering,
    )));

    Box::into_raw(Box::new(CMultiReceiver {
        opaque: receiver as *mut c_void,
    }))
}

/// Destroys a `CMultiReceiver` instance.
///
/// This function deallocates the memory associated with the `CMultiReceiver` instance.
///
/// # Arguments
///
/// * `receiver` - A raw pointer to the `CMultiReceiver` instance to destroy.
///
/// # Safety Note
///
/// The caller must ensure that `receiver` is a valid pointer to a `CMultiReceiver` instance.
/// After calling this function, the pointer `receiver` is no longer valid and must not be used.
///
#[no_mangle]
pub unsafe extern "C" fn c_multi_receiver_destroy(receiver: *mut *mut CMultiReceiver) {
    let _ = Box::from_raw(*receiver);
    (*receiver) = null_mut();
}

/// Get the number of objects being received.
///
/// This method returns the number of objects that are currently being received by the `Receiver`.
///
/// # Arguments
///
/// * `receiver` - The `CMultiReceiver` context
///
/// # Returns
///
/// The number of objects being received.
///
#[no_mangle]
pub unsafe extern "C" fn c_multi_receiver_nb_objects(receiver: &CMultiReceiver) -> usize {
    receiver.as_ref().nb_objects()
}

/// Get the number of objects in error state.
///
/// This method returns the number of objects that are currently in an error state
/// in the `Receiver`.
///
/// # Arguments
///
/// * `receiver` - The `CMultiReceiver` context
///
/// # Returns
///
/// The number of objects in error state.
///
#[no_mangle]
pub unsafe extern "C" fn c_multi_receiver_nb_objects_error(receiver: &CMultiReceiver) -> usize {
    receiver.as_ref().nb_objects_error()
}

///
/// Enable/Disable  TSI filtering
///
#[no_mangle]
pub unsafe extern "C" fn c_multi_receiver_set_tsi_filtering(
    receiver: &mut CMultiReceiver,
    enable: bool,
) {
    receiver.as_mut().set_tsi_filtering(enable);
}

///
/// Accept a TSI session for a given endpoint and TSI
///
/// # Arguments
/// * `receiver` - The `CMultiReceiver` context
/// * `endpoint` - Add the TSI filter for this endpoint.
/// * `param` - tsi The TSI value to filter.
///
#[no_mangle]
pub unsafe extern "C" fn c_multi_receiver_add_listen_tsi(
    receiver: &mut CMultiReceiver,
    endpoint: &CUDPEndpoint,
    tsi: u64,
) {
    receiver
        .as_mut()
        .add_listen_tsi(endpoint.as_ref().clone(), tsi);
}

///
/// Removes a TSI filter for a given endpoint and TSI
///
/// # Arguments
/// * `receiver` - The `CMultiReceiver` context
/// * `endpoint` - remove the TSI filter for this endpoint.
/// * `param` - The TSI value to remove the filter for.
///
#[no_mangle]
pub unsafe extern "C" fn c_multi_receiver_remove_listen_tsi(
    receiver: &mut CMultiReceiver,
    endpoint: &CUDPEndpoint,
    tsi: u64,
) {
    receiver.as_mut().remove_listen_tsi(endpoint.as_ref(), tsi);
}

///
/// Accepts all TSI sessions for a given endpoint  
///
/// # Arguments
/// * `receiver` - The `CMultiReceiver` context
/// * `endpoint` - UDP Endpoint.
///
#[no_mangle]
pub unsafe extern "C" fn c_multi_receiver_add_listen_all_tsi(
    receiver: &mut CMultiReceiver,
    endpoint: &CUDPEndpoint,
) {
    receiver
        .as_mut()
        .add_listen_all_tsi(endpoint.as_ref().clone());
}

///
/// Remove the acceptance of all TSI sessions for a given endpoint   
///
/// # Arguments
/// * `receiver` - The `CMultiReceiver` context
/// * `endpoint` - UDP Endpoint.
///
#[no_mangle]
pub unsafe extern "C" fn c_multi_receiver_remove_listen_all_tsi(
    receiver: &mut CMultiReceiver,
    endpoint: &CUDPEndpoint,
) {
    receiver.as_mut().remove_listen_all_tsi(endpoint.as_ref());
}

/// Push an ALC/LCT packet to the `Receiver`.
///
/// This method is used to push data (the payload of a UDP/IP packet) to the `Receiver`.
///
/// # Arguments
///
/// * `receiver` - The `CMultiReceiver` context
/// * `endpoint` - Endpoint of this UDP/IP packet payload.
/// * `data` - The payload of the UDP/IP packet.
/// * `len` - Length of the payload.
/// * `now` - UNIX time in milliseconds
///
/// # Returns
///
/// A `Result` indicating success (`Ok`) or an error (`Err`).
///
/// # Errors
///
/// Returns as error if the packet is not a valid
///
#[no_mangle]
pub unsafe extern "C" fn c_multi_receiver_push(
    receiver: &mut CMultiReceiver,
    endpoint: &CUDPEndpoint,
    data: *const raw::c_uchar,
    len: usize,
    now: u64,
) -> bool {
    let data_slice = unsafe {
        assert!(!data.is_null());
        std::slice::from_raw_parts(data as *const u8, len)
    };

    let now = std::time::UNIX_EPOCH + std::time::Duration::from_millis(now);
    match receiver.as_mut().push(endpoint.as_ref(), data_slice, now) {
        Ok(_) => true,
        _ => false,
    }
}

///
/// Remove FLUTE session that are closed or expired
/// Remove Objects that are expired
///
/// Cleanup should be call from time to time to avoid consuming to much memory
///
#[no_mangle]
pub unsafe extern "C" fn c_multi_receiver_cleanup(receiver: &mut CMultiReceiver, now: u64) {
    let now = std::time::UNIX_EPOCH + std::time::Duration::from_millis(now);
    receiver.as_mut().cleanup(now);
}
