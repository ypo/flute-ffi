use std::time::SystemTime;

use flute::sender::TargetAcquisition;

#[repr(u8)]
#[allow(dead_code)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum CTargetAcquisitionMode {
    /// The target acquisition will be as fast as possible.
    TargetAcquisitionAsFastAsPossible,
    /// Tranfer the object will be within a specified duration.
    TargetAcquisitionWithinDuration,
    /// Transfer the object will be within a specified time.
    TargetAcquisitionWithinTime,
}

#[repr(C)]
pub struct CTargetAcquisition {
    mode: CTargetAcquisitionMode,
    /// The parameter for the target acquisition mode, in milliseconds.
    /// For `TargetAcquisitionWithinDuration`, this is the duration within which the target should be acquired.
    /// For `TargetAcquisitionWithinTime`, this is the absolute UNIX time by which the target should be acquired.
    /// For `TargetAcquisitionAsFastAsPossible`, this is unused and should be set to 0.
    param: u64,
}

impl CTargetAcquisition {
    pub fn to_target_acquisition(&self) -> TargetAcquisition {
        match self.mode {
            CTargetAcquisitionMode::TargetAcquisitionAsFastAsPossible => {
                TargetAcquisition::AsFastAsPossible
            }
            CTargetAcquisitionMode::TargetAcquisitionWithinDuration => {
                TargetAcquisition::WithinDuration(std::time::Duration::from_millis(self.param))
            }
            CTargetAcquisitionMode::TargetAcquisitionWithinTime => TargetAcquisition::WithinTime(
                SystemTime::UNIX_EPOCH + std::time::Duration::from_millis(self.param),
            ),
        }
    }
}
