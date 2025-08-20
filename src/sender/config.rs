use std::{
    ffi::{CStr, CString},
    os::raw::{self, c_void},
    ptr::null_mut,
};

use flute::sender::PriorityQueue;

use crate::sender::{carouselrepeat::CCarouselRepeat, publishmode::CFDTPublishMode};

#[repr(C)]
pub struct CSenderConfig {
    opaque: *mut c_void,
}

impl CSenderConfig {
    pub fn as_ref(&self) -> &flute::sender::Config {
        unsafe {
            let ptr = self.opaque as *const flute::sender::Config;
            &*ptr
        }
    }

    pub fn as_mut(&self) -> &mut flute::sender::Config {
        unsafe {
            let ptr = self.opaque as *mut flute::sender::Config;
            &mut *ptr
        }
    }
}

impl Drop for CSenderConfig {
    fn drop(&mut self) {
        let _ = unsafe { Box::from_raw(self.opaque as *mut flute::sender::Config) };
    }
}

/// Create FLUTE Sender configuration
///
/// # Returns
///
/// A raw pointer to a newly allocated `CSenderConfig` struct.
///
#[no_mangle]
pub unsafe extern "C" fn c_sender_config_new() -> *mut CSenderConfig {
    let config = Box::into_raw(Box::new(flute::sender::Config::default()));
    Box::into_raw(Box::new(CSenderConfig {
        opaque: config as *mut c_void,
    }))
}

/// Destroy FLUTE Sender configuration
///
/// This function deallocates the memory associated with a FLUTE Sender configuration.
///
/// # Parameters
///
/// - `sender`: A raw pointer to the `CReceiverConfig` struct to be destroyed.
///
#[no_mangle]
pub unsafe extern "C" fn c_sender_config_destroy(config: *mut *mut CSenderConfig) {
    let _ = Box::from_raw(*config);
    (*config) = null_mut();
}

/// Set the maximum duration of the FDT (File Delivery Table) before expiration.
///
/// # Arguments
///
/// * `sender` - A mutable reference to the `CSenderConfig` struct.
/// * `duration_ms` - The maximum duration of the FDT in milliseconds.
///
#[no_mangle]
pub unsafe extern "C" fn c_sender_config_set_fdt_duration(
    sender: &mut CSenderConfig,
    duration_ms: u64,
) {
    sender.as_mut().fdt_duration = std::time::Duration::from_millis(duration_ms);
}

/// Get the maximum duration of the FDT (File Delivery Table) in milliseconds before expiration.
/// # Parameters
///
/// - `sender`: A reference to the `CSenderConfig` struct for which to get the FDT duration.
///
/// # Returns
///
/// The maximum duration in milliseconds for the FDT before expiration.
///
#[no_mangle]
pub unsafe extern "C" fn c_sender_config_get_fdt_duration(sender: &CSenderConfig) -> u64 {
    sender.as_ref().fdt_duration.as_millis() as u64
}

/// Sets the carousel repeat mode for the File Delivery Table (FDT).
///
/// This function configures how the FDT is repeated in the carousel.
/// The repeat behavior is determined by the `mode` and the optional delay in milliseconds.
/// If the `mode` is invalid, the function returns `-1`.
///
/// # Arguments
///
/// * `sender` - A mutable reference to the [`CSenderConfig`] struct where the configuration will be applied.
/// * `mode` - The repeat mode identifier:
///     * `1` — [`DelayBetweenTransfers`]: Repeat after finishing a transfer, waiting `delay_ms` before starting the next.
///     * `2` — [`IntervalBetweenStartTimes`]: Repeat at fixed intervals, starting each transfer `delay_ms` apart.
/// * `delay_ms` - Delay in milliseconds.
///
/// # Returns
///
/// * `0` on success.  
/// * `-1` if an invalid mode is provided.
///
#[no_mangle]
pub unsafe extern "C" fn c_sender_config_set_fdt_carousel_repeat(
    sender: &mut CSenderConfig,
    carousel_mode: &CCarouselRepeat,
) -> i32 {
    let c = carousel_mode.to_carousel_repeat();
    if c.is_none() {
        return -1; // Invalid mode
    }

    sender.as_mut().fdt_carousel_mode = c.unwrap();
    0
}

/// Gets the carousel repeat mode for the File Delivery Table (FDT).
///
/// This function retrieves the current repeat configuration of the FDT carousel
/// from the given sender. The result is written into the output parameters
/// `mode` and `delay_ms`, which mirror the arguments used in
/// [`c_sender_config_set_fdt_carousel_mode`].
///
/// # Arguments
///
/// * `sender` - A reference to the [`CSenderConfig`] struct containing the current configuration.
/// * `mode` - Output parameter where the repeat mode identifier will be written:
///     * `1` — [`DelayBetweenTransfers`]: Repeat after finishing a transfer, waiting `delay_ms` before starting the next.
///     * `2` — [`IntervalBetweenStartTimes`]: Repeat at fixed intervals, starting each transfer `delay_ms` apart.
/// * `delay_ms` - Output parameter where the delay (in milliseconds) will be written.  
///
#[no_mangle]
pub unsafe extern "C" fn c_sender_config_get_fdt_carousel_mode(
    sender: &CSenderConfig,
) -> CCarouselRepeat {
    CCarouselRepeat::new(Some(&sender.as_ref().fdt_carousel_mode))
}

/// Set the ID of the first FDT (File Delivery Table) entry.
///
/// # Parameters
///
/// - `sender`: A mutable reference to the `CSenderConfig` struct for which to set the FDT start ID.
/// - `id`: The ID of the first FDT.
///
#[no_mangle]
pub unsafe extern "C" fn c_sender_config_set_fdt_start_id(sender: &mut CSenderConfig, id: u32) {
    sender.as_mut().fdt_start_id = id;
}

/// Get the ID of the first FDT (File Delivery Table) entry.
///
/// # Parameters
///
/// - `sender`: A reference to the `CSenderConfig` struct for which to get the FDT start ID.
///
/// # Returns
///
/// The ID of the first File Delivery Table.
///
#[no_mangle]
pub unsafe extern "C" fn c_sender_config_get_fdt_start_id(sender: &CSenderConfig) -> u32 {
    sender.as_ref().fdt_start_id
}

/// Set the Content Encoding of the FDT (File Delivery Table).
///
/// The `cenc` parameter specifies the content encoding method:
///
/// - `0`: Do not encode content before transmission.
/// - `1`: Encode content with ZLIB.
/// - `2`: Encode content with Deflate.
/// - `3`: Encode content with Gzip.
///
/// # Parameters
///
/// - `sender`: A mutable reference to the `CSenderConfig` struct for which to set the FDT content encoding.
/// - `cenc`: The content encoding method to use for the FDT.
///
/// # Returns
///
/// Returns `true` if the content encoding method was successfully set, `false` otherwise.
///
#[no_mangle]
pub unsafe extern "C" fn c_sender_config_set_fdt_cenc(
    sender: &mut CSenderConfig,
    cenc: u8,
) -> bool {
    let cenc = match flute::core::lct::Cenc::try_from(cenc) {
        Ok(cenc) => cenc,
        _ => return false,
    };

    sender.as_mut().fdt_cenc = cenc;
    true
}

/// Get the Content Encoding of the FDT (File Delivery Table).
///
/// The returned `u8` value represents the content encoding method:
///
/// - `0`: No encoding; content is transmitted as is.
/// - `1`: ZLIB encoding.
/// - `2`: Deflate encoding.
/// - `3`: Gzip encoding.
///
/// # Parameters
///
/// - `sender`: A reference to the `CSenderConfig` struct for which to get the FDT content encoding.
///
#[no_mangle]
pub unsafe extern "C" fn c_sender_config_get_fdt_cenc(sender: &CSenderConfig) -> u8 {
    sender.as_mut().fdt_cenc as u8
}

/// Set whether to insert Sender Current Time inside ALC/LCT packets containing the FDT.
///
/// # Parameters
///
/// - `sender`: A mutable reference to the `CSenderConfig` struct for which to set SCT insertion.
/// - `enable`: A boolean indicating whether to enable (true) or disable (false) SCT insertion.
///
#[no_mangle]
pub unsafe extern "C" fn c_sender_config_set_fdt_inband_sct(
    sender: &mut CSenderConfig,
    enable: bool,
) {
    sender.as_mut().fdt_inband_sct = enable;
}

/// Get whether Sender Current Time is inserted inside ALC/LCT packets containing the FDT.
///
/// # Parameters
///
/// - `sender`: A reference to the `CSenderConfig` struct for which to get SCT insertion status.
///
/// # Returns
///
/// `true` if SCT insertion is enabled, `false` otherwise.
///
#[no_mangle]
pub unsafe extern "C" fn c_sender_config_get_fdt_inband_sct(sender: &CSenderConfig) -> bool {
    sender.as_ref().fdt_inband_sct
}

/// Set the maximum number of blocks interleaved during file transmission.
///
/// This function sets the maximum number of blocks that are interleaved during the transmission of a file.
/// Interleaving blocks helps spread out errors that may occur during transmission, potentially improving
/// resilience to burst errors. However, it can increase the complexity of reception.
///
///
/// # Parameters
///
/// - `sender`: A mutable reference to the `CSenderConfig` struct for which to set the interleave blocks.
/// - `nb`: The maximum number of blocks to interleave during file transmission.
///
#[no_mangle]
pub unsafe extern "C" fn c_sender_config_set_interleave_blocks(sender: &mut CSenderConfig, nb: u8) {
    sender.as_mut().interleave_blocks = nb;
}

/// Get the maximum number of blocks interleaved during file transmission.
///
/// # Parameters
///
/// - `sender`: A mutable reference to the `CSenderConfig` struct for which to set the interleave blocks.
/// # Returns
///
/// The maximum number of blocks interleaved during file transmission.
///
#[no_mangle]
pub unsafe extern "C" fn c_sender_config_get_interleave_blocks(sender: &CSenderConfig) -> u8 {
    sender.as_mut().interleave_blocks
}

/// Select the FLUTE sender profile used during transmission.
///
/// The `profile` parameter specifies the FLUTE sender profile:
///
/// - `0`: RFC 6726 Profile
/// - `1`: RFC 3926 Profile
///
/// If an invalid profile value is provided, the RFC 6726 Profile will be used by default.
///
/// # Parameters
///
/// - `sender`: A mutable reference to the `CSenderConfig` struct for which to set the sender profile.
/// - `profile`: The FLUTE sender profile to use: 0 for RFC 6726, 1 for RFC 3926.
///
#[no_mangle]
pub unsafe extern "C" fn c_sender_config_set_profile(sender: &mut CSenderConfig, profile: u8) {
    let profile = match profile {
        0 => flute::sender::Profile::RFC6726,
        1 => flute::sender::Profile::RFC3926,
        _ => return,
    };

    sender.as_mut().profile = profile;
}

/// Get the FLUTE sender profile used during transmission.
///
/// # Parameters
///
/// - `sender`: A reference to the `CSenderConfig` struct for which to get the sender profile.
///
/// # Returns
///
/// The FLUTE sender profile currently set: 0 for RFC 6726, 1 for RFC 3926.
///
#[no_mangle]
pub unsafe extern "C" fn c_sender_config_get_profile(sender: &CSenderConfig) -> u8 {
    sender.as_mut().profile as u8
}

/// Set the maximum number of bits to encode the TOI (Transport Object Identifier).
///
/// The `max_bit` parameter specifies the maximum number of bits for TOI encoding:
///
/// - `16`: TOI Max 16 bits
/// - `32`: TOI Max 32 bits
/// - `48`: TOI Max 48 bits
/// - `64`: TOI Max 64 bits
/// - `80`: TOI Max 80 bits
/// - `112`: TOI Max 112 bits
///
/// If an invalid value is provided, the function does nothing.
///
/// # Parameters
///
/// - `sender`: A mutable reference to the `CSenderConfig` struct for which to set the TOI max length.
/// - `max_bit`: The maximum number of bits to encode the TOI.
///
#[no_mangle]
pub unsafe extern "C" fn c_sender_config_set_toi_max_length(
    sender: &mut CSenderConfig,
    max_bit: u8,
) {
    let max_bit = match max_bit {
        16 => flute::sender::TOIMaxLength::ToiMax16,
        32 => flute::sender::TOIMaxLength::ToiMax32,
        48 => flute::sender::TOIMaxLength::ToiMax48,
        64 => flute::sender::TOIMaxLength::ToiMax64,
        80 => flute::sender::TOIMaxLength::ToiMax80,
        112 => flute::sender::TOIMaxLength::ToiMax112,
        _ => return,
    };

    sender.as_mut().toi_max_length = max_bit;
}

/// Get the maximum number of bits used to encode the TOI (Transport Object Identifier).
///
/// # Parameters
///
/// - `sender`: A reference to the `CSenderConfig` struct for which to get the TOI max length.
///
/// # Returns
///
/// The maximum number of bits used to encode the TOI:
///
/// - `16`: TOI Max 16 bits
/// - `32`: TOI Max 32 bits
/// - `48`: TOI Max 48 bits
/// - `64`: TOI Max 64 bits
/// - `80`: TOI Max 80 bits
/// - `112`: TOI Max 112 bits
///
#[no_mangle]
pub unsafe extern "C" fn c_sender_config_get_toi_max_length(sender: &CSenderConfig) -> u8 {
    match sender.as_ref().toi_max_length {
        flute::sender::TOIMaxLength::ToiMax16 => 16,
        flute::sender::TOIMaxLength::ToiMax32 => 32,
        flute::sender::TOIMaxLength::ToiMax48 => 48,
        flute::sender::TOIMaxLength::ToiMax64 => 64,
        flute::sender::TOIMaxLength::ToiMax80 => 80,
        flute::sender::TOIMaxLength::ToiMax112 => 112,
    }
}

/// Set the value of the first TOI (Transport Object Identifier) of a FLUTE session.
///
/// # Parameters
///
/// - `sender`: A mutable reference to the `CSenderConfig` struct for which to set the initial TOI value.
/// - `value`: The value of the first TOI for the FLUTE session.
///
#[no_mangle]
pub unsafe extern "C" fn c_sender_config_set_toi_initial_value(
    sender: &mut CSenderConfig,
    value: u64,
) {
    sender.as_mut().toi_initial_value = Some(value as u128);
}

/// Get the value of the first TOI (Transport Object Identifier) of a FLUTE session.
///
/// # Parameters
///
/// - `sender`: A reference to the `CSenderConfig` struct for which to get the initial TOI value.
///
/// # Returns
///
/// The value of the first TOI for the FLUTE session.
///
#[no_mangle]
pub unsafe extern "C" fn c_sender_config_get_toi_initial_value(sender: &CSenderConfig) -> u64 {
    sender.as_mut().toi_initial_value.unwrap_or_default() as u64
}

/// Add a group to the FDT-Instance.
///
/// # Parameters
///
/// - `sender`: A mutable reference to the `CSenderConfig` struct for which to add the group.
/// - `group`: A pointer to a null-terminated C string representing the group name.
///
#[no_mangle]
pub unsafe extern "C" fn c_sender_config_add_group(
    sender: &mut CSenderConfig,
    group: *const raw::c_char,
) {
    if sender.as_ref().groups.is_none() {
        sender.as_mut().groups = Some(Vec::new());
    }

    let group = CStr::from_ptr(group).to_string_lossy();
    let groups = sender.as_mut().groups.as_mut().unwrap();
    groups.push(group.into_owned());
}

/// Get the number of groups in the FDT-Instance.
///
/// # Parameters
///
/// - `sender`: A reference to the `CSenderConfig` struct for which to get the number of groups.
///
/// # Returns
///
/// The number of groups in the FDT-Instance.
///
#[no_mangle]
pub unsafe extern "C" fn c_sender_config_group_len(sender: &CSenderConfig) -> usize {
    if let Some(groups) = sender.as_ref().groups.as_ref() {
        return groups.len();
    }
    0
}

/// Get the group name at the specified index in the FDT-Instance.
///
///
/// # Parameters
///
/// - `sender`: A reference to the `CSenderConfig` struct for which to get the group name.
/// - `index`: The index of the group name to retrieve.
///
/// # Returns
///
/// A pointer to a null-terminated C string representing the group name at the specified index.
/// If the index is out of bounds or no groups are present, it returns a null pointer.
///
/// The caller is responsible for managing the memory associated with the returned pointer.
/// The pointer should be deallocated using the appropriate method, such as `c_str_destroy()`, once it is no longer needed.
///
#[no_mangle]
pub unsafe extern "C" fn c_sender_config_get_group(
    sender: &CSenderConfig,
    index: usize,
) -> *mut raw::c_char {
    if let Some(groups) = sender.as_ref().groups.as_ref() {
        return groups
            .get(index)
            .map(|g| {
                CString::new(g.clone())
                    .expect("CString conversion failed")
                    .into_raw() as *mut raw::c_char
            })
            .unwrap_or(std::ptr::null_mut());
    }

    std::ptr::null_mut()
}

/// Configure a priority queue for the FLUTE sender.
///
/// This function configures a priority queue for the FLUTE (File Delivery over Unidirectional Transport)
/// sender in the sender configuration. A priority queue is used to manage the transmission of files,
/// allowing higher priority files to be transmitted before lower priority files.
///
/// The `priority` parameter specifies the priority level of the queue, where a lower value indicates a higher priority.
///
/// The `multiplex_files` parameter specifies the maximum number of files that can be multiplexed
/// in this queue during transmission.
///
/// # Parameters
///
/// - `sender`: A mutable reference to the `CSenderConfig` struct for which to configure the priority queue.
/// - `priority`: The priority level of the queue.
/// - `multiplex_files`: The maximum number of files that can be multiplexed in this queue during transmission.
///
#[no_mangle]
pub unsafe extern "C" fn c_sender_config_add_priority_queue(
    sender: &CSenderConfig,
    priority: u32,
    multiplex_files: u32,
) {
    sender
        .as_mut()
        .set_priority_queue(priority, PriorityQueue::new(multiplex_files));
}

/// Remove a priority queue configuration from the FLUTE sender.
///
/// # Parameters
///
/// - `sender`: A reference to the `CSenderConfig` struct from which to remove the priority queue.
/// - `priority`: The priority level of the queue to remove.
///
#[no_mangle]
pub unsafe extern "C" fn c_sender_config_remove_priority_queue(
    sender: &CSenderConfig,
    priority: u32,
) {
    sender.as_mut().remove_priority_queue(priority);
}

#[no_mangle]
pub unsafe extern "C" fn c_sender_config_get_publish_mode(
    sender: &CSenderConfig,
    fdt_publish_mode: CFDTPublishMode,
) {
    sender.as_mut().fdt_publish_mode = fdt_publish_mode.to_fdt_publish_mode();
}

#[no_mangle]
pub unsafe extern "C" fn c_sender_config_set_publish_mode(
    sender: &CSenderConfig,
) -> CFDTPublishMode {
    CFDTPublishMode::from_fdt_publish_mode(sender.as_mut().fdt_publish_mode)
}
