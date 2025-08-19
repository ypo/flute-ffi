use std::{
    ffi::CString,
    os::raw::{self, c_void},
    ptr::null_mut,
    rc::Rc,
    time::{Duration, UNIX_EPOCH},
};

use flute::{
    core::UDPEndpoint,
    receiver::writer::{ObjectMetadata, ObjectWriterBuilder, ObjectWriterBuilderResult},
};

use crate::{
    receiver::{objectmetadata::CObjectMetadata, objectwriteraction::CObjectWriterAction},
    CUDPEndpoint,
};

use super::objectwriter::CObjectWriter;

/// Function type for opening a file.
///
/// This function type represents the signature of a function used to open a file.
/// It takes an `CUDPEndpoint`, `CObjectMetadata`, `tsi` (Transport Session Identifier),
/// and `toi` (Transport Object Identifier) as arguments and returns an `i32` file handle.
///
/// # Arguments
///
/// * `endpoint` - The `CUDPEndpoint` from where the file has been received.
/// * `meta` - The `CObjectMetadata` of the file.
/// * `tsi` - The Transport Session Identifier of this FLUTE Session.
/// * `toi` - The Transport Object Identifier of the FLUTE Object.
///
/// # Returns
///
/// An `i32` file handle >= 0 if successful, or an error code.
///
pub type OpenFn =
    extern "C" fn(endpoint: &CUDPEndpoint, meta: &CObjectMetadata, tsi: u64, toi: u64) -> i32;

/// Function type for writing data to a file.
///
/// # Arguments
///
/// * `file_handle` - An `i32` file handle returned from the open file function.
/// * `data` - A pointer to a buffer of data to write to the file.
/// * `length` - The length of the data buffer in bytes.
///
/// # Returns
/// 0 on success, or an error code if the write operation fails.
///
pub type WriteFn = extern "C" fn(i32, data: *const raw::c_uchar, length: usize) -> i32;

/// Function type for completing a file reception with success.
///
/// # Arguments
///
/// * `file_handle` - An `i32` file handle
///
pub type CompleteFn = extern "C" fn(i32);

/// Function type for handling errors during a file reception operation.
///
/// # Arguments
///
/// * `file_handle` - An `i32` file handle
///
pub type ErrorFn = extern "C" fn(i32);

/// Function type for handling interrupted file reception operation.
///
/// # Arguments
///
/// * `file_handle` - An `i32` file handle
///
pub type InterruptedFn = extern "C" fn(i32);

/// Function type for checking if MD5 checksum verification is enabled.
///
/// # Arguments
///
/// * `file_handle` - An `i32` file handle
///
pub type CheckMD5EnabledFn = extern "C" fn(i32) -> bool;

pub type ObjectWriterActionFn = extern "C" fn(
    endpoint: &CUDPEndpoint,
    tsi: u64,
    toi: u64,
    meta: &CObjectMetadata,
) -> CObjectWriterAction;

/// Function type for modifying the cache duration of a file.
///
/// # Arguments
///
/// * `endpoint` - The `CUDPEndpoint` from where the file has been received.
/// * `tsi` - The Transport Session Identifier of this FLUTE Session.
/// * `toi` - The Transport Object Identifier of the FLUTE Object.
/// * `meta` - The `CObjectMetadata` of the file.
///
pub type SetCacheDurationFn =
    extern "C" fn(endpoint: &CUDPEndpoint, tsi: u64, toi: u64, meta: &CObjectMetadata);

/// Function type for handling the reception of FDT (File Delivery Table) data.
///
/// # Arguments
///
/// * `endpoint` - The `CUDPEndpoint` from where the FDT data is received.
/// * `tsi` - The Transport Session Identifier of this FLUTE Session.
/// * `fdt_xml` - A pointer to a buffer containing the FDT XML data.
/// * `expires_time` - The time when the FDT data expires.
/// * `now` - The current time.
///
pub type FDTReceivedFn = extern "C" fn(
    endpoint: &CUDPEndpoint,
    tsi: u64,
    fdt_xml: *const raw::c_char,
    expires_time: u64,
    now: u64,
);

#[repr(C)]
pub struct CObjectWriterBuilder {
    opaque: *mut c_void,
}

/// Create a new Object Write Builder.
///
/// # Arguments
///
/// * `open_cb` - The callback function for opening a file.
/// * `write_cb` - The callback function for writing data to a file.
/// * `complete_cb` - The callback function for completing a file write operation.
/// * `error_cb` - The callback function for handling errors during a file write operation.
/// * `set_cache_duration_cb` - The callback function for setting the cache duration of a file.
/// * `fdt_received_cb` - The callback function for handling the reception of FDT (File Delivery Table) data.
///
/// # Returns
///
/// A raw pointer to a new `CObjectWriterBuilder` instance.
#[no_mangle]
pub unsafe extern "C" fn c_object_writer_builder_new(
    open_cb: OpenFn,
    write_cb: WriteFn,
    complete_cb: CompleteFn,
    error_cb: ErrorFn,
    interrupted_cb: InterruptedFn,
    set_cache_duration_cb: SetCacheDurationFn,
    fdt_received_cb: FDTReceivedFn,
    check_md5_enabled_cb: CheckMD5EnabledFn,
    object_receiver_action_cb: ObjectWriterActionFn,
) -> *mut CObjectWriterBuilder {
    let builder = Box::into_raw(Box::new(ObjectWriterOpaque::new(
        open_cb,
        write_cb,
        complete_cb,
        error_cb,
        interrupted_cb,
        set_cache_duration_cb,
        fdt_received_cb,
        check_md5_enabled_cb,
        object_receiver_action_cb,
    )));

    Box::into_raw(Box::new(CObjectWriterBuilder {
        opaque: builder as *mut c_void,
    }))
}

/// Destroy a `CObjectWriterBuilder`.
///
/// # Arguments
///
/// * `obj` - A raw pointer to the `CObjectWriterBuilder` instance to destroy.
///
/// # Safety Note
///
/// The caller must ensure that `obj` is a valid pointer to a `CObjectWriterBuilder` instance.
/// After calling this function, the pointer `obj` is no longer valid and must not be used.
///
#[no_mangle]
pub unsafe extern "C" fn c_object_writer_builder_destroy(obj: *mut *mut CObjectWriterBuilder) {
    let _ = Box::from_raw(*obj);
    (*obj) = null_mut();
}

impl CObjectWriterBuilder {
    fn as_ref(&self) -> &ObjectWriterOpaque {
        unsafe {
            let ptr = self.opaque as *const ObjectWriterOpaque;
            &*ptr
        }
    }

    pub fn builder(&self) -> Rc<dyn ObjectWriterBuilder> {
        self.as_ref().builder.clone()
    }
}

impl Drop for CObjectWriterBuilder {
    fn drop(&mut self) {
        let _ = unsafe { Box::from_raw(self.opaque as *mut ObjectWriterOpaque) };
    }
}

struct ObjectWriterOpaque {
    builder: Rc<ObjectWriterBuilderImpl>,
}

impl ObjectWriterOpaque {
    fn new(
        open_cb: OpenFn,
        write_cb: WriteFn,
        complete_cb: CompleteFn,
        error_cb: ErrorFn,
        interrupted_cb: InterruptedFn,
        set_cache_duration_cb: SetCacheDurationFn,
        fdt_received_cb: FDTReceivedFn,
        check_md5_enabled_cb: CheckMD5EnabledFn,
        object_receiver_action_cb: ObjectWriterActionFn,
    ) -> Self {
        ObjectWriterOpaque {
            builder: Rc::new(ObjectWriterBuilderImpl::new(
                open_cb,
                write_cb,
                complete_cb,
                error_cb,
                interrupted_cb,
                set_cache_duration_cb,
                fdt_received_cb,
                check_md5_enabled_cb,
                object_receiver_action_cb,
            )),
        }
    }
}

struct ObjectWriterBuilderImpl {
    open_cb: OpenFn,
    write_cb: WriteFn,
    complete_cb: CompleteFn,
    error_cb: ErrorFn,
    interrupted_cb: InterruptedFn,
    set_cache_duration_cb: SetCacheDurationFn,
    fdt_received_cb: FDTReceivedFn,
    check_md5_enabled_cb: CheckMD5EnabledFn,
    object_receiver_action_cb: ObjectWriterActionFn,
}

impl ObjectWriterBuilderImpl {
    fn new(
        open_cb: OpenFn,
        write_cb: WriteFn,
        complete_cb: CompleteFn,
        error_cb: ErrorFn,
        interrupted_cb: InterruptedFn,
        set_cache_duration_cb: SetCacheDurationFn,
        fdt_received_cb: FDTReceivedFn,
        check_md5_enabled_cb: CheckMD5EnabledFn,
        object_receiver_action_cb: ObjectWriterActionFn,
    ) -> Self {
        ObjectWriterBuilderImpl {
            open_cb,
            write_cb,
            complete_cb,
            error_cb,
            interrupted_cb,
            set_cache_duration_cb,
            fdt_received_cb,
            check_md5_enabled_cb,
            object_receiver_action_cb,
        }
    }
}

impl ObjectWriterBuilder for ObjectWriterBuilderImpl {
    fn new_object_writer(
        &self,
        endpoint: &flute::core::UDPEndpoint,
        tsi: &u64,
        toi: &u128,
        meta: &flute::receiver::writer::ObjectMetadata,
        _now: std::time::SystemTime,
    ) -> ObjectWriterBuilderResult {
        let action = (self.object_receiver_action_cb)(
            &CUDPEndpoint::new(endpoint.clone()),
            tsi.clone(),
            toi.clone() as u64,
            &CObjectMetadata::new(meta.clone()),
        );

        match action {
            CObjectWriterAction::StoreObject => {
                let writer = CObjectWriter::new(
                    endpoint,
                    tsi.clone(),
                    toi.clone(),
                    meta,
                    self.open_cb,
                    self.write_cb,
                    self.complete_cb,
                    self.error_cb,
                    self.interrupted_cb,
                    self.check_md5_enabled_cb,
                );

                ObjectWriterBuilderResult::StoreObject(Box::new(writer))
            }
            CObjectWriterAction::ObjectAlreadyReceived => {
                ObjectWriterBuilderResult::ObjectAlreadyReceived
            }
            CObjectWriterAction::AbortReception => ObjectWriterBuilderResult::Abort,
        }
    }

    fn fdt_received(
        &self,
        endpoint: &UDPEndpoint,
        tsi: &u64,
        fdt_xml: &str,
        expires: std::time::SystemTime,
        _meta: &ObjectMetadata,
        _transfer_duration: Duration,
        now: std::time::SystemTime,
        _ext_time: Option<std::time::SystemTime>,
    ) {
        let endpoint = CUDPEndpoint::new(endpoint.clone());
        let fdt_xml = CString::new(fdt_xml.to_owned()).unwrap();
        let expires = expires.duration_since(UNIX_EPOCH).unwrap().as_millis() as u64;
        let now = now.duration_since(UNIX_EPOCH).unwrap().as_millis() as u64;
        (self.fdt_received_cb)(
            &endpoint,
            tsi.clone(),
            fdt_xml.as_ptr() as *const raw::c_char,
            expires,
            now,
        )
    }

    fn update_cache_control(
        &self,
        endpoint: &flute::core::UDPEndpoint,
        tsi: &u64,
        toi: &u128,
        meta: &flute::receiver::writer::ObjectMetadata,
        _now: std::time::SystemTime,
    ) {
        let endpoint = CUDPEndpoint::new(endpoint.clone());
        let meta = CObjectMetadata::new(meta.clone());
        (self.set_cache_duration_cb)(&endpoint, tsi.clone(), toi.clone() as u64, &meta)
    }
}
