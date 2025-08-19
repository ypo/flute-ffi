use flute::sender::CarouselRepeatMode;

#[repr(u8)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum CCarouselRepeatMode {
    /// The carousel will only transfer a single item.
    SingleTransfer = 0,
    /// The carousel will transfer items with a delay between each transfer.
    DelayBetweenTransfers = 1,
    /// The carousel will transfer items at regular intervals.
    IntervalBetweenStartTimes = 2,
}

#[repr(C)]
pub struct CCarouselRepeat {
    /// The repeat mode for the carousel.
    mode: CCarouselRepeatMode,
    /// The parameter for the repeat mode, in milliseconds.
    /// For `DelayBetweenTransfers`, this is the delay between transfers.
    /// For `IntervalBetweenStartTimes`, this is the interval between start times.
    /// For `SingleTransfer`, this is unused and should be set to 0.
    param: u64,
}

impl CCarouselRepeat {
    pub fn to_carousel_repeat(&self) -> Option<CarouselRepeatMode> {
        match self.mode {
            CCarouselRepeatMode::SingleTransfer => None,
            CCarouselRepeatMode::DelayBetweenTransfers => {
                Some(CarouselRepeatMode::DelayBetweenTransfers(
                    std::time::Duration::from_millis(self.param),
                ))
            }
            CCarouselRepeatMode::IntervalBetweenStartTimes => {
                Some(CarouselRepeatMode::IntervalBetweenStartTimes(
                    std::time::Duration::from_millis(self.param),
                ))
            }
        }
    }

    pub fn new(r: Option<&CarouselRepeatMode>) -> Self {
        match r {
            Some(CarouselRepeatMode::DelayBetweenTransfers(d)) => CCarouselRepeat {
                mode: CCarouselRepeatMode::DelayBetweenTransfers,
                param: d.as_millis() as u64,
            },
            Some(CarouselRepeatMode::IntervalBetweenStartTimes(d)) => CCarouselRepeat {
                mode: CCarouselRepeatMode::IntervalBetweenStartTimes,
                param: d.as_millis() as u64,
            },
            None => CCarouselRepeat {
                mode: CCarouselRepeatMode::SingleTransfer,
                param: 0,
            },
        }
    }
}
