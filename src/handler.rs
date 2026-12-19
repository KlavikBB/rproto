use crate::Frame;
use crate::error::HandlerError;
use crate::payload::build_response_payload;
use crate::status::StatusCode;

pub fn handle_request(frame: &Frame) -> Result<Frame, HandlerError> {
    if !frame.opcode().is_request() {
        return Err(HandlerError::ExpectedRequest);
    }
    let status = if !frame.opcode().is_known() {
        StatusCode::UNKNOWN_OPCODE
    } else if str::from_utf8(frame.payload()).is_err() {
        StatusCode::ERROR
    } else {
        StatusCode::OK
    };

    let payload = build_response_payload(status, "").map_err(HandlerError::FrameCreationFailed)?;

    Frame::new(frame.opcode().to_response(), payload).map_err(HandlerError::FrameCreationFailed)
}
