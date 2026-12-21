use rproto::{handle_request, read_frame, write_frame};
use std::error::Error;
use std::net::{TcpListener, TcpStream};

fn handle_client(stream: &mut TcpStream) -> Result<(), Box<dyn Error>> {
    loop {
        let request = read_frame(stream)?;

        let response = match request {
            Some(frame) => handle_request(&frame)?,
            None => {
                println!("client disconnected");
                return Ok(());
            }
        };

        write_frame(&response, stream)?;
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let listener = TcpListener::bind("127.0.0.1:8585")?;

    loop {
        let (mut stream, peer_addr) = listener.accept()?;
        println!("client connected: {}", peer_addr);

        match handle_client(&mut stream) {
            Ok(_) => (),
            Err(err) => eprintln!("client connection error: {}", err),
        }
    }
}
