use std::{
	net::{
		TcpListener, 
		TcpStream,
		Ipv4Addr,
		SocketAddrV4
	},
};

mod request;
pub use request::Request;
mod response;
pub use response::Response;
mod method;
mod error;
pub use error::{Result, Error, ErrorKind};

type BStr = Box<str>;

// take in &str for address or search for open adddresses?
pub async fn init_server() -> Result<()>{
	//let ipv4 = we can decide when we set up the server online;
	// Alternatively use port 0 to choose a random one
	let socket = SocketAddrV4::new(Ipv4Addr::LOCALHOST, 8080);
	let listener = TcpListener::bind(socket)?;
	for stream in listener.incoming() {
		let stream = stream?;
		if let Err(err) = handle_connection(stream).await{ // gracefully logs connection errors
			eprintln!("connection error: {err:?}");
		}
	}
	Ok(())
}

async fn handle_connection(mut stream: TcpStream) -> Result<()>{
	let response = Request::from_stream(&stream)
		.and_then(Response::try_from).unwrap_or_else(Response::from);
	response.send(&mut stream)
}
