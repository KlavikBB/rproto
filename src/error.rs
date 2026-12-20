use std::io::Error;

#[derive(Debug, PartialEq)]
pub enum FrameError {
    PayloadTooLarge,
}

#[derive(Debug, PartialEq)]
pub enum DeserializeError {
    IncompleteHeader,
    PayloadLengthMismatch,
}

#[derive(Debug, PartialEq)]
pub enum HandlerError {
    ExpectedRequest,
    FrameCreationFailed(FrameError),
}

#[derive(Debug)]
pub enum StreamError {
    FrameError(FrameError),
    IoError(Error),
}
