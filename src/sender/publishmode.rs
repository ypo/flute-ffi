use flute::sender::FDTPublishMode;

#[repr(u8)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum CFDTPublishMode {
    FullFDT,
    ObjectsBeingTransferred,
}

impl CFDTPublishMode {
    pub fn to_fdt_publish_mode(&self) -> FDTPublishMode {
        match self {
            CFDTPublishMode::FullFDT => FDTPublishMode::FullFDT,
            CFDTPublishMode::ObjectsBeingTransferred => FDTPublishMode::ObjectsBeingTransferred,
        }
    }

    pub fn from_fdt_publish_mode(mode: FDTPublishMode) -> Self {
        match mode {
            FDTPublishMode::FullFDT => CFDTPublishMode::FullFDT,
            FDTPublishMode::ObjectsBeingTransferred => CFDTPublishMode::ObjectsBeingTransferred,
        }
    }
}
