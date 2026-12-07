//! File:           server/Response.rs
//! Description:    Defines Response struct 
//! Programmer:     Eyassu Mongalo, Caleb Neil, Claude Opus 5.5
//! Created:        2026-11-01
//!
//! # Revisions
//! - Eyassu Mongalo  2026-11-02 Use of custom error handling
//! - Caleb Neil      2026-11-14 Serve the correct pages
//! - Eyassu Mongalo  2026-11-22 Make errors still serve page
//! - Claude Opus 5.5 2026-12-04 Improve parsing
//! - Caleb Neil      2026-12-05 rate limiter middleware
use super::{BStr, Request, error::{Result, Error, ErrorKind}};
use heychef_scraper::scraper::{self, ScraperError};
use std::path::{Component, Path, PathBuf};
use smol::{net::TcpStream, prelude::*};

// Folder that holds the built frontend; every static file is served from here.
const STATIC_ROOT: &str = "../frontend/dist";

///HTTP response implementation
///[`from_request`]: Response::from_request
///[`from_error`]: Response::from_error
///[`file`]: Response::file
///[`build_path`]: Response::build_path
///[`scrape`]: Response::scrape
///[`json`]: Response::json
///[`get_type`]: Response::get_type
///[`send`]: Response::send
pub struct Response {
	pub code: u16,
	pub text: BStr,
	pub headers: Vec<(BStr, BStr)>,
	pub inner: Vec<u8>,
}

impl Response {
	/// Response::from_request: generate Response based off request
	///
	/// # Preconditions
	/// A valid Request
	///
	/// # Postconditions
	/// A Response may be build
	///
	/// # Errors
	/// Will return errors that are returned by Response::scrape and Response::file
	///
	/// # Panics
	/// Never panics.
	pub async fn from_request(request: Request) -> Result<Self> {
		match request.path() {
			"/api/scrapeURL" => Response::scrape(&request).await,
			path => Response::file(path).await,
		}
	}

	/// Response::from_error: generate Response based off error
	///
	/// # Preconditions
	/// A valid Request
	///
	/// # Postconditions
	/// A Response will be build
	///
	/// # Errors
	/// None
	///
	/// # Panics
	/// Never panics.
	pub async fn from_error(value: Error) -> Self {
		let mut headers: Vec<(BStr, BStr)> = Vec::new();
		let (code, text) = match value.kind() {
			ErrorKind::InvalidRequest => (400, "BAD REQUEST"),
			ErrorKind::PermissionDenied => (403, "FORBIDDEN"),
			ErrorKind::NotFound => (404, "NOT FOUND"),
			ErrorKind::InvalidMethod => (405, "METHOD NOT ALLOWED"),
			ErrorKind::TooManyRequests { retry_after } => {
				headers.push(("Retry-After".into(), retry_after.to_string().into()));
				(429, "TOO MANY REQUESTS")
			}
			ErrorKind::IO(_) => (500, "INTERNAL SERVER ERROR"),
		};

		let inner = if code == 429 {
			headers.push(("Content-Type".into(), "text/plain".into()));
			b"Too many requests, slow down.".to_vec()
		} else {
			smol::fs::read(Path::new(STATIC_ROOT).join("index.html"))
				.await.unwrap_or_default()
		};
		Self { code, text: text.into(), headers: headers, inner }
	}

	/// Response::file: generate Response based off a file
	///
	/// # Preconditions
	/// A valid file string
	///
	/// # Postconditions
	/// A Response may be build
	///
	/// # Errors
	/// Return error if Response::build_path or smol::fs::read fails
	///
	/// # Panics
	/// Never panics.
	async fn file(path: &str) -> Result<Self> {
		let path = Response::build_path(path)?;
		let inner = smol::fs::read(&path).await?;
		let headers = vec![("Content-Type".into(), Response::get_type(&path).into())];
		Ok(Self { code: 200, text: "OK".into(), headers, inner })
	}


	/// Response::build_path: Maps a request path like `/assets/app.js` to a file inside STATIC_ROOT
	///
	/// # Preconditions
	/// A valid path string
	///
	/// # Postconditions
	/// A Response may be build
	///
	/// # Errors
	/// Return error if a path could not be generated
	///
	/// # Panics
	/// Never panics.
	fn build_path(req_path: &str) -> Result<PathBuf> {
		let root = Path::new(STATIC_ROOT);
		let mut path = root.to_path_buf();
		for segment in req_path.split('/') {
			// Skip the empty pieces from leading, trailing, or doubled slashes
			if segment.is_empty() || segment == "." {
				continue;
			}
			// Each piece must be one plain file or folder name. This rejects "..",
			// and on Windows also "..\.." and drive letters like "C:", which
			// would otherwise let a request escape STATIC_ROOT.
			let mut parts = Path::new(segment).components();
			match (parts.next(), parts.next()) {
				(Some(Component::Normal(_)), None) => path.push(segment),
				_ => return Err(Error::new(ErrorKind::PermissionDenied)),
			}
		}
		if path.is_dir() {
			path.push("index.html");
		}
		if path.is_file() {
			return Ok(path);
		}
		// Paths without a file extension, like "/recipe/pasta", are pages that
		// React Router handles in the browser, so send the app and let it
		// render the page. A missing file like "/assets/missing.js" stays a 404.
		if path.extension().is_none() {
			return Ok(root.join("index.html"));
		}
		Err(Error::new(ErrorKind::NotFound))
	}

	/// Response::scrape: run scraper on Request, building a Response
	///
	/// # Preconditions
	/// A valid Request
	///
	/// # Postconditions
	/// A Response will be build
	///
	/// # Errors
	/// None, result is used only to match the return type of the Response::file method
	///
	/// # Panics
	/// Never panics.
	async fn scrape(request: &Request) -> Result<Self> {
		let Some(url) = request.query().get("url") else {
			eprintln!("scrape request missing url parameter");
			return Ok(Response::json(400, "BAD REQUEST", r#"{"error":"missing url parameter"}"#.into()));
		};
		println!("scraping {url}");
		let target = url.to_string();
		// scraper::run blocks on its own tokio runtime, so keep it off the smol executor.
		Ok(match smol::unblock(move || scraper::run(&target)).await {
			Ok(recipe_json) => {
				println!("scraped {url}: {recipe_json}");
				Response::json(200, "OK", recipe_json)
			}
			Err(ScraperError::UnsupportedSite(_)) => {
				eprintln!("unsupported site: {url}");
				Response::json(400, "BAD REQUEST", r#"{"error":"unsupported site"}"#.into())
			}
			Err(ScraperError::Blocked(_)) => {
				eprintln!("blocked by bot protection: {url}");
				Response::json(502, "BAD GATEWAY", r#"{"error":"this site blocked automated access; please add the recipe manually"}"#.into())
			}
			Err(err) => {
				eprintln!("scraper failed: {err}");
				Response::json(502, "BAD GATEWAY", r#"{"error":"failed to scrape recipe"}"#.into())
			}
		})
	}

	/// Response::json: Builds a response given a code, text, and body segment
	///
	/// # Preconditions
	/// Valid code, test, and body
	///
	/// # Postconditions
	/// A Response will be build
	///
	/// # Errors
	/// None
	///
	/// # Panics
	/// Never panics.
	fn json(code: u16, text: &str, body: String) -> Self {
		let headers = vec![("Content-Type".into(), "application/json".into())];
		Self { code, text: text.into(), headers, inner: body.into_bytes() }
	}

	/// Response::get_type: Get's a type as a string given a path
	///
	/// # Preconditions
	/// Valid Path
	///
	/// # Postconditions
	/// A string associated with the type will be returned
	///
	/// # Errors
	/// None
	///
	/// # Panics
	/// Never panics.
	fn get_type(path: &Path) -> &'static str {
	    match path.extension().and_then(std::ffi::OsStr::to_str) {
	        Some("html") => "text/html",
	        Some("css") => "text/css",
	        Some("js") => "application/javascript",
	        Some("json") => "application/json",
	        Some("png") => "image/png",
	        Some("jpg") | Some("jpeg") => "image/jpeg",
	        Some("gif") => "image/gif",
  	      Some("svg") => "image/svg+xml",
    	    _ => "application/octet-stream",
    	}
	}

	/// Response::send: write response to TcpStream
	///
	/// # Preconditions
	/// Valid Response and TcpStream
	///
	/// # Postconditions
	/// The stream may have the response written to it
	///
	/// # Errors
	/// IO errors will cause an early return with the associated Error
	///
	/// # Panics
	/// Never panics.
	pub async fn send(&self, stream: &mut TcpStream) -> Result<()>{
		let mut head = format!("HTTP/1.1 {} {}\r\n", self.code, self.text);
		for (name, value) in &self.headers {
    		head.push_str(&format!("{name}: {value}\r\n"));
		}
		head.push_str(&format!("Content-Length: {}\r\n\r\n", self.inner.len()));

		stream.write_all(head.as_bytes()).await?;
		stream.write_all(&self.inner).await?;
		stream.flush().await?;
		Ok(())
	}
}
