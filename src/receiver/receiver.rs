use std::{
    os::raw::{self, c_void},
    ptr::null_mut,
};

use flute::receiver::Receiver;

use crate::CUDPEndpoint;

use super::{config::CReceiverConfig, objectwriterbuilder::CObjectWriterBuilder};

#[repr(C)]
pub struct CReceiver {
    opaque: *mut c_void,
}

impl Drop for CReceiver {
    fn drop(&mut self) {
        let _ = unsafe { Box::from_raw(self.opaque as *mut Receiver) };
    }
}

///
/// Create a new FLUTE Receiver
/// # Arguments
///
/// * `endpoint` - The `UDPEndpoint` from where the data are received.
/// * `tsi` - The Transport Session Identifier of this FLUTE Session.
/// * `writer` - An `ObjectWriterBuilder` used for writing received objects.
/// * `config` - Configuration for the `Receiver`.
///
/// # Returns
///
/// A new `Receiver` instance.
///
/// # Safety Note
///
/// The returned pointer must be freed using `c_receiver_destroy`.
///
#[no_mangle]
pub unsafe extern "C" fn c_receiver_new(
    endpoint: &mut CUDPEndpoint,
    tsi: u64,
    writer: &CObjectWriterBuilder,
    config: &CReceiverConfig,
) -> *mut CReceiver {
    let receiver = Box::into_raw(Box::new(Receiver::new(
        endpoint.as_ref(),
        tsi,
        writer.builder(),
        Some(config.as_ref().clone()),
    )));

    Box::into_raw(Box::new(CReceiver {
        opaque: receiver as *mut c_void,
    }))
}

/// Free the FLUTE Receiver.
///
/// # Arguments
///
/// * `receiver` - The `CReceiver` pointer to be freed.
///
/// # Safety Note
///
/// It is the caller's responsibility to ensure that `receiver` is a valid pointer
/// allocated by `c_receiver_new`. Passing an invalid pointer can lead to undefined behavior.
///
///
#[no_mangle]
pub unsafe extern "C" fn c_receiver_destroy(receiver: *mut *mut CReceiver) {
    let _ = Box::from_raw(*receiver);
    (*receiver) = null_mut();
}

/// Check if the receiver is expired.
///
/// This method checks whether the receiver is expired and returns `true` if it is.
/// This indicates that the receiver should be destroyed.
///
/// # Arguments
///
/// * `receiver` - The `CReceiver` context
///
/// # Returns
///
/// `true` if the receiver is expired, otherwise `false`.
///
#[no_mangle]
pub unsafe extern "C" fn c_receiver_is_expired(receiver: &CReceiver) -> bool {
    receiver.as_ref().is_expired()
}

/// Get the number of objects being received.
///
/// This method returns the number of objects that are currently being received by the `Receiver`.
///
/// # Arguments
///
/// * `receiver` - The `CReceiver` context
///
/// # Returns
///
/// The number of objects being received.
///
#[no_mangle]
pub unsafe extern "C" fn c_receiver_nb_objects(receiver: &CReceiver) -> usize {
    receiver.as_ref().nb_objects()
}

/// Get the number of objects in error state.
///
/// This method returns the number of objects that are currently in an error state
/// in the `Receiver`.
///
/// # Arguments
///
/// * `receiver` - The `CReceiver` context
///
/// # Returns
///
/// The number of objects in error state.
///
#[no_mangle]
pub unsafe extern "C" fn c_receiver_nb_objects_error(receiver: &CReceiver) -> usize {
    receiver.as_ref().nb_objects_error()
}

/// Push an ALC/LCT packet to the `Receiver`.
///
/// This method is used to push data (the payload of a UDP/IP packet) to the `Receiver`.
///
/// # Arguments
///
/// * `receiver` - The `CReceiver` context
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
pub unsafe extern "C" fn c_receiver_push(
    receiver: &mut CReceiver,
    data: *const raw::c_uchar,
    len: usize,
    now: u64,
) -> bool {
    let data_slice = unsafe {
        assert!(!data.is_null());
        std::slice::from_raw_parts(data as *const u8, len)
    };

    let now = std::time::UNIX_EPOCH + std::time::Duration::from_millis(now);

    match receiver.as_mut().push_data(data_slice, now) {
        Ok(_) => true,
        _ => false,
    }
}

impl CReceiver {
    fn as_ref(&self) -> &Receiver {
        unsafe {
            let ptr = self.opaque as *const Receiver;
            &*ptr
        }
    }

    fn as_mut(&mut self) -> &mut Receiver {
        unsafe {
            let ptr = self.opaque as *mut Receiver;
            &mut *ptr
        }
    }
}
