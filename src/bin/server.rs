use rproto::{handle_request, read_frame, write_frame};
use std::error::Error;
use std::net::TcpListener;

fn main() -> Result<(), Box<dyn Error>> {
    let listener = TcpListener::bind("127.0.0.1:8585")?;

    let (mut stream, peer_addr) = listener.accept()?;
    println!("client connected: {}", peer_addr);

    let request = read_frame(&mut stream)?;

    let response = match request {
        Some(frame) => handle_request(&frame)?,
        None => {
            println!("client disconnected");
            return Ok(());
        }
    };

    write_frame(&response, &mut stream)?;

    Ok(())
}
