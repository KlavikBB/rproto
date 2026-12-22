use std::error::Error;
use std::fmt::{Display, Formatter, Result};
use std::io;
use std::str::Utf8Error;

#[derive(Debug, PartialEq)]
pub enum FrameError {
    PayloadTooLarge,
}

impl Display for FrameError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        write!(f, "payload too large")
    }
}

impl Error for FrameError {}

#[derive(Debug, PartialEq)]
pub enum DeserializeError {
    IncompleteHeader,
    PayloadLengthMismatch,
}

impl Display for DeserializeError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            DeserializeError::IncompleteHeader => write!(f, "incomplete frame header"),
            DeserializeError::PayloadLengthMismatch => write!(f, "payload length mismatch"),
        }
    }
}

impl Error for DeserializeError {}

#[derive(Debug, PartialEq)]
pub enum HandlerError {
    ExpectedRequest,
    ExpectedResponse,
    OpcodeMismatch,
    EmptyResponsePayload,
    InvalidResponseUtf8(Utf8Error),
    FrameCreationFailed(FrameError),
}

impl Display for HandlerError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            HandlerError::ExpectedRequest => write!(f, "expected a request frame"),
            HandlerError::ExpectedResponse => write!(f, "expected a response frame"),
            HandlerError::OpcodeMismatch => write!(f, "response opcode does not match request"),
            HandlerError::EmptyResponsePayload => write!(f, "response payload is empty"),
            HandlerError::InvalidResponseUtf8(err) => {
                write!(f, "invalid UTF-8 in response diagnostic message: {}", err)
            }
            HandlerError::FrameCreationFailed(err) => write!(f, "frame creation failed: {}", err),
        }
    }
}

impl Error for HandlerError {}

#[derive(Debug)]
pub enum StreamError {
    FrameError(FrameError),
    IoError(io::Error),
}

impl Display for StreamError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            StreamError::FrameError(err) => write!(f, "frame creation failed: {}", err),
            StreamError::IoError(err) => write!(f, "I/O error: {}", err),
        }
    }
}

impl Error for StreamError {}
