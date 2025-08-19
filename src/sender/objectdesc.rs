use std::{
    ffi::{c_char, CStr},
    os::raw::c_void,
    ptr::{null, null_mut},
};

use flute::{core::lct::Cenc, sender::ObjectDesc};
use url::Url;

use crate::{
    oti::COti,
    sender::{
        cachecontrol::CCacheControl, carouselrepeat::CCarouselRepeat,
        targetacquisition::CTargetAcquisition,
    },
};

#[repr(C)]
pub struct CObjectDesc {
    opaque: *mut c_void,
}

impl Drop for CObjectDesc {
    fn drop(&mut self) {
        if self.opaque != null_mut() {
            let _ = unsafe { Box::from_raw(self.opaque as *mut ObjectDesc) };
        }
    }
}

impl CObjectDesc {
    pub fn take(mut self) -> Box<ObjectDesc> {
        let obj = unsafe { Box::from_raw(self.opaque as *mut ObjectDesc) };
        self.opaque = null_mut();
        obj
    }
}

/// Destroy a `CObjectDesc` instance.
///
/// Sets the given `obj` pointer to null after freeing the memory.
///
/// # Arguments
///
/// * `obj`: A mutable pointer to a mutable pointer to a `CObjectDesc` that needs to be destroyed.
///
#[no_mangle]
pub unsafe extern "C" fn c_object_desc_destroy(obj: *mut *mut CObjectDesc) {
    let _ = Box::from_raw(*obj);
    (*obj) = null_mut();
}

/// Creates a new `CObjectDesc` instance based on the provided file path and parameters.
///
///
/// # Arguments
///
/// * `path`: A C string representing the path to the file.
/// * `content_location`: A C string representing the content location URI, can be NULL.
/// * `content_type`: A C string representing the content type.
/// * `cache_in_ram`: A boolean indicating whether to cache the object in RAM.
/// * `max_transfer_count`: The maximum transfer count.
/// * `carousel_delay_ms`: The delay in milliseconds before repeating the object in the carousel. A value < 0 means transfer only once.
/// * `cache_control_type`: The cache control type. `0`: NoCache, `1`: MaxStale, `2`: Expires.
/// * `cache_control_param`: The cache control expiration time in milliseconds. Only applicable if `cache_control_type` is `2`.
/// * `cenc`: The CENC (Common Encryption) value.
/// * `inband_cenc`: A boolean indicating whether in-band CENC is used.
/// * `oti`: A pointer to the `COti` struct. Can be NULL.
/// * `md5`: A boolean indicating whether to calculate MD5.
///
/// # CENC Values
///
/// - `0`: Do not encode content before transmission.
/// - `1`: Encode content with ZLIB.
/// - `2`: Encode content with Deflate.
/// - `3`: Encode content with Gzip.
///
/// # Returns
///
/// A mutable pointer to a newly created `CObjectDesc` instance.
///
#[no_mangle]
pub unsafe extern "C" fn c_object_desc_new_from_file(
    path: *const c_char,
    content_location: *const c_char,
    content_type: *const c_char,
    cache_in_ram: bool,
    max_transfer_count: u32,
    carousel_repeat_mode: CCarouselRepeat,
    target_acquisition: CTargetAcquisition,
    cache_control: CCacheControl,
    cenc: u8,
    inband_cenc: bool,
    oti: *const COti,
    md5: bool,
) -> *mut CObjectDesc {
    let path = CStr::from_ptr(path).to_string_lossy();
    let content_location = match content_location == std::ptr::null() {
        true => None,
        false => Url::parse(&CStr::from_ptr(content_location).to_string_lossy()).ok(),
    };
    let content_type = CStr::from_ptr(content_type).to_string_lossy();
    let cache_control = cache_control.to_cache_control();

    let cenc = match Cenc::try_from(cenc) {
        Ok(cenc) => cenc,
        Err(_) => return null_mut(),
    };

    let oti = match oti != null() {
        true => Some((*oti).as_ref().clone()),
        _ => None,
    };

    let carousel_mode = carousel_repeat_mode.to_carousel_repeat();
    let target_acquisition = target_acquisition.to_target_acquisition();

    let object = match ObjectDesc::create_from_file(
        &std::path::Path::new(&path.into_owned()),
        content_location.as_ref(),
        &content_type,
        cache_in_ram,
        max_transfer_count,
        carousel_mode,
        Some(target_acquisition),
        cache_control,
        None,
        cenc,
        inband_cenc,
        oti,
        md5,
    ) {
        Ok(object) => object,
        Err(_) => return null_mut(),
    };

    Box::into_raw(Box::new(CObjectDesc {
        opaque: Box::into_raw(object) as *mut c_void,
    }))
}

/// Creates a new `CObjectDesc` instance based on the provided buffer and parameters.
///
/// # Arguments
///
/// * `data`: A pointer to the buffer containing the data.
/// * `data_len`: The length of the data buffer.
/// * `content_location`: A C string representing the content location URI, can be NULL.
/// * `content_type`: A C string representing the content type.
/// * `max_transfer_count`: The maximum transfer count.
/// * `carousel_delay_ms`: The delay in milliseconds before repeating the object in the carousel. A value < 0 means transfer only once.
/// * `cache_control_type`: The cache control type. `0`: NoCache, `1`: MaxStale, `2`: Expires.
/// * `cache_control_expires`: The cache control expiration time in milliseconds. Only applicable if `cache_control_type` is `2`.
/// * `cenc`: The CENC (Common Encryption) value.
/// * `inband_cenc`: A boolean indicating whether in-band CENC is used.
/// * `oti`: A pointer to the `COti` struct. Can be NULL.
/// * `md5`: A boolean indicating whether to calculate MD5.
///
/// # CENC Values
///
/// - `0`: Do not encode content before transmission.
/// - `1`: Encode content with ZLIB.
/// - `2`: Encode content with Deflate.
/// - `3`: Encode content with Gzip.
///
/// # Returns
///
/// A mutable pointer to a newly created `CObjectDesc` instance.
///
#[no_mangle]
pub unsafe extern "C" fn c_object_desc_new_from_buffer(
    data: *const u8,
    data_len: usize,
    content_location: *const c_char,
    content_type: *const c_char,
    max_transfer_count: u32,
    carousel_repeat: CCarouselRepeat,
    target_acquisition: CTargetAcquisition,
    cache_control_type: CCacheControl,
    cenc: u8,
    inband_cenc: bool,
    oti: *const COti,
    md5: bool,
) -> *mut CObjectDesc {
    let content_location = match Url::parse(&CStr::from_ptr(content_location).to_string_lossy()) {
        Ok(content_location) => content_location,
        Err(_) => return null_mut(),
    };

    let content_type = CStr::from_ptr(content_type).to_string_lossy();
    let cache_control = cache_control_type.to_cache_control();

    let cenc = match Cenc::try_from(cenc) {
        Ok(cenc) => cenc,
        Err(_) => return null_mut(),
    };

    let oti = match oti != null() {
        true => Some((*oti).as_ref().clone()),
        _ => None,
    };

    let carousel_mode = carousel_repeat.to_carousel_repeat();
    let target_acquisition = target_acquisition.to_target_acquisition();
    let content = std::slice::from_raw_parts(data, data_len);

    let object = match ObjectDesc::create_from_buffer(
        content.to_vec(),
        &content_type,
        &content_location,
        max_transfer_count,
        carousel_mode,
        Some(target_acquisition),
        cache_control,
        None,
        cenc,
        inband_cenc,
        oti,
        md5,
    ) {
        Ok(object) => object,
        Err(_) => return null_mut(),
    };

    Box::into_raw(Box::new(CObjectDesc {
        opaque: Box::into_raw(object) as *mut c_void,
    }))
}
