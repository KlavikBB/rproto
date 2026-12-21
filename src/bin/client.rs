use rproto::{Frame, Opcode, handle_response, read_frame, write_frame};
use std::error::Error;
use std::io;
use std::net::TcpStream;

fn main() -> Result<(), Box<dyn Error>> {
    let mut stream = TcpStream::connect("127.0.0.1:8585")?;

    let request = Frame::new(Opcode::REQ_MESSAGE, "Hello".as_bytes().to_vec())?;
    write_frame(&request, &mut stream)?;

    match read_frame(&mut stream)? {
        Some(frame) => {
            let status_code = handle_response(&request, &frame)?;
            println!("response received");
            println!("opcode: 0x{:x}", frame.opcode().as_byte());
            println!("status code: 0x{:x}", status_code);
        }
        None => {
            return Err(io::Error::new(
                io::ErrorKind::UnexpectedEof,
                "server disconnected before sending a response",
            )
            .into());
        }
    }

    Ok(())
}
