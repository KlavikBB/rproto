use rproto::{Frame, Opcode, handle_response, read_frame, write_frame};
use std::error::Error;
use std::io;
use std::io::Write;
use std::net::TcpStream;

fn main() -> Result<(), Box<dyn Error>> {
    let mut input = String::new();
    let mut stdout = io::stdout();
    let mut stream = TcpStream::connect("127.0.0.1:8585")?;

    loop {
        stdout.write_all(b"> ")?;
        stdout.flush()?;

        if io::stdin().read_line(&mut input)? == 0 {
            break;
        }

        let message = input.trim();

        if message == "quit" {
            break;
        }

        let request = match Frame::new(Opcode::REQ_MESSAGE, message.as_bytes().to_vec()) {
            Ok(frame) => frame,
            Err(err) => {
                eprintln!("frame creation failed: {}", err);
                input.clear();
                continue;
            }
        };

        write_frame(&request, &mut stream)?;

        match read_frame(&mut stream)? {
            Some(frame) => {
                let (status_code, message) = handle_response(&request, &frame)?;
                println!("response received");
                println!("opcode: 0x{:x}", frame.opcode().as_byte());
                println!("status code: 0x{:x}", status_code);
                if !message.is_empty() {
                    println!("diagnostic message: {:}", message);
                }
            }
            None => {
                return Err(io::Error::new(
                    io::ErrorKind::UnexpectedEof,
                    "server disconnected before sending a response",
                )
                .into());
            }
        }
        input.clear();
    }

    Ok(())
}
