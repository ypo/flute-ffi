
#[repr(u8)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum CObjectWriterAction {
    StoreObject,
    ObjectAlreadyReceived,
    AbortReception,
}
