use super::{BStr, Request, error::{Result, Error, ErrorKind}};
use heychef_scraper::scraper::{self, ScraperError};
use std::path::{Component, Path, PathBuf};
use smol::{net::TcpStream, prelude::*};

// Folder that holds the built frontend; every static file is served from here.
const STATIC_ROOT: &str = "../frontend/dist";

pub struct Response {
	pub code: u16,
	pub text: BStr,
	pub headers: Vec<(BStr, BStr)>,
	pub inner: Vec<u8>,
}

impl Response {
	pub async fn from_request(request: Request) -> Result<Self> {
		match request.path() {
			"/api/scrapeURL" => Response::scrape(&request).await,
			path => Response::file(path).await,
		}
	}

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

	async fn file(path: &str) -> Result<Self> {
		let path = Response::build_path(path)?;
		let inner = smol::fs::read(&path).await?;
		let headers = vec![("Content-Type".into(), Response::get_type(&path).into())];
		Ok(Self { code: 200, text: "OK".into(), headers, inner })
	}

	// Maps a request path like "/assets/app.js" to a file inside STATIC_ROOT.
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

	fn json(code: u16, text: &str, body: String) -> Self {
		let headers = vec![("Content-Type".into(), "application/json".into())];
		Self { code, text: text.into(), headers, inner: body.into_bytes() }
	}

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
