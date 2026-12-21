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

pub fn handle_response(req_frame: &Frame, frame: &Frame) -> Result<StatusCode, HandlerError> {
    if !frame.opcode().is_response() {
        return Err(HandlerError::ExpectedResponse);
    }

    if frame.opcode() != req_frame.opcode().to_response() {
        return Err(HandlerError::OpcodeMismatch);
    }

    if frame.payload().is_empty() {
        return Err(HandlerError::EmptyResponsePayload);
    }

    Ok(StatusCode::from_byte(frame.payload()[0]))
}
