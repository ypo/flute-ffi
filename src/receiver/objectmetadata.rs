use std::{
    ffi::CString,
    os::raw::{self, c_void},
};

#[repr(C)]
pub struct CObjectMetadata {
    opaque: *mut c_void,
}

impl CObjectMetadata {
    pub fn new(obj: flute::receiver::writer::ObjectMetadata) -> Self {
        let obj = Box::into_raw(Box::new(obj));
        CObjectMetadata {
            opaque: obj as *mut c_void,
        }
    }

    pub fn as_ref(&self) -> &flute::receiver::writer::ObjectMetadata {
        unsafe {
            let ptr = self.opaque as *const flute::receiver::writer::ObjectMetadata;
            &*ptr
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn c_object_metadata_content_location(
    obj: &CObjectMetadata,
) -> *mut raw::c_char {
    CString::new(obj.as_ref().content_location.as_str())
        .expect("CString conversion failed")
        .into_raw() as *mut raw::c_char
}

#[no_mangle]
pub unsafe extern "C" fn c_object_metadata_content_length(obj: &CObjectMetadata) -> usize {
    obj.as_ref().content_length.unwrap_or_default()
}

#[no_mangle]
pub unsafe extern "C" fn c_object_metadata_content_type(obj: &CObjectMetadata) -> *mut raw::c_char {
    obj.as_ref()
        .content_type
        .as_ref()
        .map(|g| {
            CString::new(g.clone())
                .expect("CString conversion failed")
                .into_raw() as *mut raw::c_char
        })
        .unwrap_or(std::ptr::null_mut())
}

#[no_mangle]
pub unsafe extern "C" fn c_object_metadata_cache_control(
    obj: &CObjectMetadata,
    cache_control_type: &mut u8,
    cache_control_param: &mut u64,
) {
    match obj.as_ref().cache_control {
        flute::receiver::writer::ObjectCacheControl::NoCache => {
            *cache_control_type = 0;
            *cache_control_param = 0;
        }
        flute::receiver::writer::ObjectCacheControl::MaxStale => {
            *cache_control_type = 1;
            *cache_control_param = 0;
        }
        flute::receiver::writer::ObjectCacheControl::ExpiresAt(system_time) => {
            *cache_control_type = 2;
            *cache_control_param = system_time
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_millis() as u64;
        }
        flute::receiver::writer::ObjectCacheControl::ExpiresAtHint(system_time) => {
            *cache_control_type = 3;
            *cache_control_param = system_time
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_millis() as u64;
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn c_object_metadata_md5(obj: &CObjectMetadata) -> *mut raw::c_char {
    obj.as_ref()
        .md5
        .as_ref()
        .map(|g| {
            CString::new(g.clone())
                .expect("CString conversion failed")
                .into_raw() as *mut raw::c_char
        })
        .unwrap_or(std::ptr::null_mut())
}

#[no_mangle]
pub unsafe extern "C" fn c_object_metadata_groups_length(obj: &CObjectMetadata) -> usize {
    obj.as_ref()
        .groups
        .as_ref()
        .map(|g| g.len())
        .unwrap_or_default()
}

#[no_mangle]
pub unsafe extern "C" fn c_object_metadata_groups_at(
    obj: &CObjectMetadata,
    index: usize,
) -> *mut raw::c_char {
    if let Some(groups) = obj.as_ref().groups.as_ref() {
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

impl Drop for CObjectMetadata {
    fn drop(&mut self) {
        let _ =
            unsafe { Box::from_raw(self.opaque as *mut flute::receiver::writer::ObjectMetadata) };
    }
}
