use crate::StatusCode;
use crate::error::FrameError;

pub fn build_response_payload(status: StatusCode, message: &str) -> Result<Vec<u8>, FrameError> {
    if message.len() > 254 {
        Err(FrameError::PayloadTooLarge)
    } else {
        let mut payload = Vec::with_capacity(message.len() + 1);
        payload.push(status.as_byte());
        payload.extend_from_slice(message.as_bytes());
        Ok(payload)
    }
}
