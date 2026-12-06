use std::{io, net::{IpAddr, Ipv4Addr, SocketAddrV4}, sync::Arc, time::Duration};
use smol::{net::{TcpListener, TcpStream}, prelude::*, Timer};

mod request;
use request::Request;
mod response;
use response::Response;
mod method;
mod error;
use error::{Error, Result};
mod rate_limit;
use rate_limit::RateLimiter;

type BStr = Box<str>;

pub async fn init_server() -> Result<()>{
	// listen on all IPv4 interfaces so Docker can forward connections to the server
	let socket = SocketAddrV4::new(Ipv4Addr::UNSPECIFIED, 8080);
	let listener = TcpListener::bind(socket).await?;
	let limiter = Arc::new(RateLimiter::new(60.0, 10.0));
	
	loop {
		let (stream, peer) = match listener.accept().await {
			Ok(conn) => conn,
			Err(err) => { eprintln!("accept error: {err}"); continue; }
		};
		let limiter = Arc::clone(&limiter);

		smol::spawn(async move {
			let timeout = async {
				// Covers a worst-case scrape: browser start + 20s page load + 10s challenge wait.
				Timer::after(Duration::from_secs(45)).await;
				Err::<(), Error>(Error::from(io::Error::from(io::ErrorKind::TimedOut)))
			};
			if let Err(err) = handle_connection(stream, peer.ip(), &limiter).or(timeout).await{ // gracefully logs connection errors
				eprintln!("connection error: {err:?}");
			}
		}).detach();
	}
}

async fn handle_connection(mut stream: TcpStream, ip: IpAddr, limiter: &RateLimiter) -> Result<()>{
	let response = match respond(&mut stream, ip, limiter).await {
		Ok(res) => res,
		Err(err) => Response::from_error(err).await,
	};
	response.send(&mut stream).await
}

async fn respond(stream: &mut TcpStream, ip: IpAddr, limiter: &RateLimiter) -> Result<Response> {
	let request = Request::from_stream(stream).await;
	limiter.check(ip)?;
	Response::from_request(request?).await
}
