#[derive(Debug, PartialEq)]
pub enum FrameError {
    PayloadTooLarge,
}

#[derive(Debug, PartialEq)]
pub enum DeserializeError {
    IncompleteHeader,
    PayloadLengthMismatch,
}
