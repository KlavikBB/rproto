use rproto::Frame;
use rproto::Opcode;
use rproto::StreamError::FrameError;
use rproto::StreamError::IoError;
use rproto::read_frame;
use std::io::{Cursor, Error, ErrorKind, Read};

struct PartialReader {
    data: Vec<u8>,
    position: usize,
}

impl Read for PartialReader {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        if self.position < self.data.len() && !buf.is_empty() {
            buf[0..1].copy_from_slice(&self.data[self.position..self.position + 1]);
            self.position += 1;
            Ok(1)
        } else {
            Ok(0)
        }
    }
}

struct InterruptedReader {
    attempts: usize,
    data: Vec<u8>,
    position: usize,
}

impl Read for InterruptedReader {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        self.attempts += 1;
        if self.attempts > 3 {
            if self.position < self.data.len() && !buf.is_empty() {
                buf[0..1].copy_from_slice(&self.data[self.position..self.position + 1]);
                self.position += 1;
                return Ok(1);
            } else {
                return Ok(0);
            }
        }
        Err(Error::new(ErrorKind::Interrupted, "interrupt test error"))
    }
}

struct FailingReader {}

impl Read for FailingReader {
    fn read(&mut self, _: &mut [u8]) -> std::io::Result<usize> {
        Err(Error::other("read test error"))
    }
}

#[test]
fn test_read_frame() {
    let message = Frame::new(Opcode::REQ_MESSAGE, vec![0x48, 0x65, 0x6C, 0x6C, 0x6F]).unwrap();
    let mut reader = Cursor::new(message.serialize());

    assert_eq!(read_frame(&mut reader).unwrap(), Some(message));
}

#[test]
fn test_read_empty_payload() {
    let message = Frame::new(Opcode::REQ_MESSAGE, vec![]).unwrap();
    let mut reader = Cursor::new(message.serialize());

    assert_eq!(read_frame(&mut reader).unwrap(), Some(message));
}

#[test]
fn test_read_eof() {
    let mut reader = Cursor::new([]);

    assert_eq!(read_frame(&mut reader).unwrap(), None);
}

#[test]
fn test_read_incomplete_header() {
    let mut reader = Cursor::new([0x01]);

    match read_frame(&mut reader).unwrap_err() {
        FrameError(_) => panic!(),
        IoError(err) => assert_eq!(err.kind(), ErrorKind::UnexpectedEof),
    };
}

#[test]
fn test_read_truncated_payload() {
    let mut reader = Cursor::new([0x01, 0x05, 0x48, 0x65]);

    match read_frame(&mut reader).unwrap_err() {
        FrameError(_) => panic!(),
        IoError(err) => assert_eq!(err.kind(), ErrorKind::UnexpectedEof),
    };
}

#[test]
fn test_read_multiple_frames() {
    let message1 = Frame::new(Opcode::REQ_MESSAGE, vec![0x41]).unwrap();
    let message2 = Frame::new(Opcode::REQ_MESSAGE, vec![0x42]).unwrap();
    let mut full_message = message1.serialize();
    full_message.extend_from_slice(message2.serialize().as_slice());
    let mut reader = Cursor::new(full_message);

    assert_eq!(read_frame(&mut reader).unwrap(), Some(message1));
    assert_eq!(read_frame(&mut reader).unwrap(), Some(message2));
    assert_eq!(read_frame(&mut reader).unwrap(), None);
}

#[test]
fn test_read_partial() {
    let message = Frame::new(Opcode::REQ_MESSAGE, vec![0x48, 0x65, 0x6C, 0x6C, 0x6F]).unwrap();
    let mut reader = PartialReader {
        position: 0,
        data: message.serialize(),
    };

    assert_eq!(read_frame(&mut reader).unwrap(), Some(message));
    assert_eq!(read_frame(&mut reader).unwrap(), None);
}

#[test]
fn test_read_interrupted() {
    let message = Frame::new(Opcode::REQ_MESSAGE, vec![0x48, 0x65, 0x6C, 0x6C, 0x6F]).unwrap();
    let mut reader = InterruptedReader {
        attempts: 0,
        position: 0,
        data: message.serialize(),
    };

    assert_eq!(read_frame(&mut reader).unwrap(), Some(message));
    assert_eq!(read_frame(&mut reader).unwrap(), None);
}

#[test]
fn test_read_io_error() {
    let mut reader = FailingReader {};

    match read_frame(&mut reader).unwrap_err() {
        FrameError(_) => panic!(),
        IoError(err) => {
            assert_eq!(err.to_string(), "read test error");
            assert_eq!(err.kind(), ErrorKind::Other);
        }
    };
}
