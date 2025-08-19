use std::{os::raw::c_void, ptr::null_mut, sync::Arc};

use flute::sender::Sender;

use crate::{oti::COti, CUDPEndpoint};

use super::{
    config::CSenderConfig,
    objectdesc::CObjectDesc,
    observer::{CObserver, SenderEventFn},
};

#[repr(C)]
pub struct CSender {
    opaque: *mut c_void,
}

impl Drop for CSender {
    fn drop(&mut self) {
        let _ = unsafe { Box::from_raw(self.opaque as *mut Sender) };
    }
}

impl CSender {
    fn as_ref(&self) -> &Sender {
        unsafe {
            let ptr = self.opaque as *const Sender;
            &*ptr
        }
    }

    fn as_mut(&mut self) -> &mut Sender {
        unsafe {
            let ptr = self.opaque as *mut Sender;
            &mut *ptr
        }
    }
}

/// Creates a new FLUTE Sender
///
/// # Arguments
///
/// * `endpoint`: A reference to a `CUDPEndpoint` representing the UDP endpoint.
/// * `tsi`: The TSI (Transfer Session Identifier) for the sender.
/// * `oti`: A reference to a `COti` representing the Object Transport Information.
/// * `config`: A reference to a `CSenderConfig` containing sender configuration settings.
///
/// # Returns
///
/// A mutable pointer to a newly created `CSender` instance.
///
#[no_mangle]
pub unsafe extern "C" fn c_sender_new(
    endpoint: &CUDPEndpoint,
    tsi: u64,
    oti: &COti,
    config: &CSenderConfig,
) -> *mut CSender {
    let sender = Box::into_raw(Box::new(Sender::new(
        endpoint.as_ref().clone(),
        tsi,
        oti.as_ref(),
        config.as_ref(),
    )));
    Box::into_raw(Box::new(CSender {
        opaque: sender as *mut c_void,
    }))
}

/// Destroys a `CSender` instance and sets the pointer to null.
///
///
/// # Arguments
///
/// * `sender`: A mutable pointer to a mutable pointer to a `CSender` instance that needs to be destroyed.
///
#[no_mangle]
pub unsafe extern "C" fn c_sender_destroy(sender: *mut *mut CSender) {
    let _ = Box::from_raw(*sender);
    (*sender) = null_mut();
}

/// Subscribes a callback function to a `CSender` instance.
/// # Arguments
///
/// * `sender`: A mutable reference to a `CSender` instance.
/// * `cb`: A `SenderEventFn` callback function to subscribe to the `CSender` instance.
///
#[no_mangle]
pub unsafe extern "C" fn c_sender_subscribe(sender: &mut CSender, cb: SenderEventFn) {
    sender.as_mut().subscribe(Arc::new(CObserver {
        on_sender_event_cb: cb,
    }))
}

/// Adds an object to a `CSender` instance with the specified priority.
///
/// # Arguments
///
/// * `sender`: A mutable reference to a `CSender` instance.
/// * `priority`: The priority queue to add the object.
/// * `object`: The object to add. The function takes ownership of the object.
///
/// # Returns
///
/// The TOI (Transfer Object Identifier) of the added object.
///
#[no_mangle]
pub unsafe extern "C" fn c_sender_add_object(
    sender: &mut CSender,
    priority: u32,
    object: *mut *mut CObjectDesc,
) -> u64 {
    let box_object = Box::from_raw(*object);
    let box_object = box_object.take();
    (*object) = null_mut();

    sender
        .as_mut()
        .add_object(priority, box_object)
        .unwrap_or_default() as u64
}

/// Checks if an object with the specified TOI (Transfer Object Identifier) is added to the `CSender` instance.
///
/// # Arguments
///
/// * `sender`: A reference to a `CSender` instance.
/// * `toi`: The TOI (Transfer Object Identifier) of the object to check.
///
/// # Returns
///
/// `true` if the object with the given TOI is added to the sender, `false` otherwise.
///
#[no_mangle]
pub unsafe extern "C" fn c_sender_is_added(sender: &CSender, toi: u64) -> bool {
    sender.as_ref().is_added(toi as u128)
}

/// Removes an object with the specified TOI (Transfer Object Identifier) from the `CSender` instance.
///
/// # Arguments
///
/// * `sender`: A mutable reference to a `CSender` instance.
/// * `toi`: The TOI (Transfer Object Identifier) of the object to remove.
///
/// # Returns
///
/// `true` if the object with the given TOI was successfully removed from the sender, `false` otherwise.
///
#[no_mangle]
pub unsafe extern "C" fn c_sender_remove_object(sender: &mut CSender, toi: u64) -> bool {
    sender.as_mut().remove_object(toi as u128)
}

/// Returns the number of objects currently added to the `CSender` instance.
///
/// # Arguments
///
/// * `sender`: A reference to a `CSender` instance.
///
/// # Returns
///
/// The number of objects currently added to the `CSender`.
///
#[no_mangle]
pub unsafe extern "C" fn c_sender_nb_objects(sender: &CSender) -> usize {
    sender.as_ref().nb_objects()
}

/// Publishes modifications to the FDT (File Delivery Table).
///
/// This function generates an updated version of the FDT based on the modifications
/// made to the sender (such as adding or removing objects) and prepares it for transfer.
///
/// # Arguments
///
/// * `sender`: A mutable reference to a `CSender` instance.
/// * `now`: The current time in milliseconds since the UNIX epoch.
///
#[no_mangle]
pub unsafe extern "C" fn c_sender_publish(sender: &mut CSender, now: u64) {
    let now = std::time::UNIX_EPOCH + std::time::Duration::from_millis(now);
    sender.as_mut().publish(now).ok();
}

/// Informs that the FDT (File Delivery Table) is complete.
///
/// This function marks the `CSender` instance as complete, indicating that no new
/// objects should be added after this call. Attempting to call `add_object()` after
/// this function will result in undefined behavior.
///
/// After calling this function, a subsequent call to `publish()` is required to
/// publish the modifications made to the FDT.
///
/// # Arguments
///
/// * `sender`: A mutable reference to a `CSender` instance.
///
#[no_mangle]
pub unsafe extern "C" fn c_sender_set_complete(sender: &mut CSender) {
    sender.as_mut().set_complete();
}

/// Reads the next ALC/LCT packet from the `CSender` instance.
///
/// This function reads the next ALC/LCT packet from the `CSender` instance, encapsulates
/// it into a UDP/IP payload, and returns a pointer to the payload data.
///
/// # Arguments
///
/// * `sender`: A mutable reference to a `CSender` instance.
/// * `len`: A mutable pointer to store the length of the packet.
/// * `now`: The current time in milliseconds since the UNIX epoch.
///
/// # Returns
///
/// - A pointer to the next ALC/LCT packet data, or null if there is no new packet to be transferred.
///
/// # Safety
///
/// - The caller is responsible for managing the memory pointed to by the returned pointer.
/// It must be freed by called `c_sender_read_free_data`
///
#[no_mangle]
pub unsafe extern "C" fn c_sender_read(sender: &mut CSender, len: *mut usize, now: u64) -> *mut u8 {
    let now = std::time::UNIX_EPOCH + std::time::Duration::from_millis(now);
    let mut buffer = match sender.as_mut().read(now) {
        Some(buffer) => buffer,
        None => return null_mut(),
    };

    let raw_ptr = buffer.as_mut_ptr();
    let out_len = buffer.len();
    std::mem::forget(buffer);

    *len = out_len;
    raw_ptr
}

/// Frees the memory allocated for the ALC/LCT packet data.
///
/// This function should be used to free the memory allocated for the ALC/LCT packet data
/// returned by the `c_sender_read` function.
///
/// # Arguments
///
/// * `data`: A pointer to the ALC/LCT packet data to free.
/// * `len`: The length of the data buffer in bytes.
///
/// # Safety
///
/// - The `data` pointer should point to valid memory allocated by `c_sender_read`.
///
#[no_mangle]
pub unsafe extern "C" fn c_sender_read_free_data(data: *mut u8, len: usize) {
    let _ = unsafe { Vec::from_raw_parts(data, len, len) };
}
