//! File:           server/mod.rs
//! Description:    server module file, holds necessary code for use by main.rs
//! Programmer:     Eyassu Mongalo, Sean Crosby, Caleb Neil
//! Created:        2026-11-01
//!
//! # Revisions
//! - Eyassu Mongalo 2026-11-02 Use of SocketAddrV4 to initialize TcpListener
//! - Caleb Neil     2026-11-14 Log Errors
//! - Eyassu Mongalo 2026-11-22 Use of asynchornous operations on handle connection
//! - Caleb Neil     2026-12-05 RateLimiter support and switch to smol for async net operations
//! - Sean Crosby    2026-12-05 Increase timeout time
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

/// init_server: Initialize server on port 8080
///
/// # Preconditions
/// Nothing
///
/// # Postconditions
/// The server is initialized
///
/// # Errors
/// Errors can occur during IO operations fail for TcpListener
/// as well as timing out
///
/// # Panics
/// Never panics.
pub async fn init_server() -> Result<()>{
	// listen on all IPv4 interfaces so Docker can forward connections to the server
	let socket = SocketAddrV4::new(Ipv4Addr::UNSPECIFIED, 8080);
	let listener = TcpListener::bind(socket).await?;
	let limiter = Arc::new(RateLimiter::new(60.0, 10.0));
	
	// loop indefinitely to find accepted listeners to establish a connection with
	loop {
		let (stream, peer) = match listener.accept().await {
			Ok(conn) => conn,
			Err(err) => { eprintln!("accept error: {err}"); continue; }
		};
		let limiter = Arc::clone(&limiter);

		// attempt to handle connection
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

/// handle_connection: Handles connectionn created by tcp stream
///
/// # Preconditions
/// TcpStream accepted, valid IP address, Rate Limiter working
///
/// # Postconditions
/// A response is sent
///
/// # Errors
/// Errors may happen during the sending of a response which will cause an early return
///
/// # Panics
/// Never panics.
async fn handle_connection(mut stream: TcpStream, ip: IpAddr, limiter: &RateLimiter) -> Result<()>{
	let response = match respond(&mut stream, ip, limiter).await {
		Ok(res) => res,
		Err(err) => Response::from_error(err).await,
	};
	response.send(&mut stream).await
}

/// respond: Builds a response based off the HTTP Request generated from the TcpStream
///
/// # Preconditions
/// TcpStream accepted, valid IP address, Rate Limiter working
///
/// # Postconditions
/// A response is sent
///
/// # Errors
/// Errors may be caused by the rate limiter or generating
/// a request from the TcpStream which lead to an early return
///
/// # Panics
/// Never panics.
async fn respond(stream: &mut TcpStream, ip: IpAddr, limiter: &RateLimiter) -> Result<Response> {
	let request = Request::from_stream(stream).await;
	limiter.check(ip)?;
	Response::from_request(request?).await
}
