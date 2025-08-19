use std::{
    sync::atomic::{AtomicI32, Ordering},
    time::SystemTime,
};

use flute::receiver::writer::ObjectWriter;

use crate::{
    receiver::objectwriterbuilder::{CheckMD5EnabledFn, InterruptedFn},
    CUDPEndpoint,
};

use super::{
    objectmetadata::CObjectMetadata,
    objectwriterbuilder::{CompleteFn, ErrorFn, OpenFn, WriteFn},
};

pub struct CObjectWriter {
    toi: u128,
    tsi: u64,
    meta: CObjectMetadata,
    endpoint: CUDPEndpoint,
    open_cb: OpenFn,
    write_cb: WriteFn,
    complete_cb: CompleteFn,
    error_cb: ErrorFn,
    interrupted_cb: InterruptedFn,
    check_md5_enabled_cb: CheckMD5EnabledFn,
    handle: AtomicI32,
}

impl CObjectWriter {
    pub fn new(
        endpoint: &flute::core::UDPEndpoint,
        tsi: u64,
        toi: u128,
        meta: &flute::receiver::writer::ObjectMetadata,
        open_cb: OpenFn,
        write_cb: WriteFn,
        complete_cb: CompleteFn,
        error_cb: ErrorFn,
        interrupted_cb: InterruptedFn,
        check_md5_enabled_cb: CheckMD5EnabledFn,
    ) -> Self {
        CObjectWriter {
            toi,
            tsi,
            meta: CObjectMetadata::new(meta.clone()),
            endpoint: CUDPEndpoint::new(endpoint.clone()),
            open_cb,
            write_cb,
            complete_cb,
            error_cb,
            interrupted_cb,
            check_md5_enabled_cb,
            handle: AtomicI32::new(-1),
        }
    }
}

impl ObjectWriter for CObjectWriter {
    fn open(&self, _now: SystemTime) -> flute::error::Result<()> {
        let handle = (self.open_cb)(&self.endpoint, &self.meta, self.tsi, self.toi as u64);
        if handle < 0 {
            return Err(flute::error::FluteError::new("Fail to open file"));
        }

        self.handle.store(handle, Ordering::SeqCst);

        Ok(())
    }

    fn write(&self, _sbn: u32, data: &[u8], _now: SystemTime) -> flute::error::Result<()> {
        let success = (self.write_cb)(
            self.handle.load(Ordering::SeqCst),
            data.as_ptr(),
            data.len(),
        );

        if success != 0 {
            return Err(flute::error::FluteError::new("Fail to write data"));
        }

        Ok(())
    }

    fn complete(&self, _now: SystemTime) {
        (self.complete_cb)(self.handle.load(Ordering::SeqCst))
    }

    fn error(&self, _now: SystemTime) {
        (self.error_cb)(self.handle.load(Ordering::SeqCst))
    }

    fn interrupted(&self, _now: std::time::SystemTime) {
        (self.interrupted_cb)(self.handle.load(Ordering::SeqCst))
    }

    fn enable_md5_check(&self) -> bool {
        (self.check_md5_enabled_cb)(self.handle.load(Ordering::SeqCst))
    }
}
