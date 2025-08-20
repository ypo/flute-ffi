
#[repr(u8)]
#[allow(dead_code)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum CObjectWriterAction {
    StoreObject,
    ObjectAlreadyReceived,
    AbortReception,
}
