use std::io::{ErrorKind, Read, Write};

use crate::{Frame, Opcode, StreamError};

pub fn read_frame(input: &mut impl Read) -> Result<Option<Frame>, StreamError> {
    let mut first_byte = [0];
    loop {
        match input.read(&mut first_byte) {
            Ok(bytes) => {
                if bytes < 1 {
                    return Ok(None);
                } else {
                    break;
                }
            }
            Err(err) => {
                if err.kind() == ErrorKind::Interrupted {
                    continue;
                } else {
                    return Err(StreamError::IoError(err));
                }
            }
        }
    }
    let mut second_byte = [0];
    input
        .read_exact(&mut second_byte)
        .map_err(StreamError::IoError)?;

    let mut payload = vec![0; second_byte[0] as usize];
    input
        .read_exact(&mut payload)
        .map_err(StreamError::IoError)?;
    let opcode = Opcode::from_byte(first_byte[0]);
    let frame = Frame::new(opcode, payload).map_err(StreamError::FrameError)?;
    Ok(Some(frame))
}

pub fn write_frame(frame: &Frame, buf: &mut impl Write) -> Result<(), StreamError> {
    let serialized = frame.serialize();
    buf.write_all(&serialized).map_err(StreamError::IoError)?;
    Ok(())
}
