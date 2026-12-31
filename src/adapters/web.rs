//! The one HTTPS client for every web source. oMLX has its own, so local text cannot take a web
//! route.

use std::time::Duration;

use reqwest::header::HeaderMap;
use reqwest::{Client, StatusCode, redirect};

use crate::domain::web::WebFailure;

/// The largest known reply is a day of matches, at about 30 KB.
const LARGEST_REPLY: usize = 4 << 20;
const CONNECT: Duration = Duration::from_secs(10);
const DEADLINE: Duration = Duration::from_secs(20);

#[derive(Clone)]
pub struct Web(Client);

pub struct Reply {
    pub status: StatusCode,
    pub headers: HeaderMap,
    pub body: Vec<u8>,
}

impl Web {
    pub fn new() -> Self {
        Self::with(true)
    }

    /// Reaches a stub server on this Mac.
    #[cfg(test)]
    pub fn without_encryption() -> Self {
        Self::with(false)
    }

    fn with(https_only: bool) -> Self {
        let client = Client::builder()
            .https_only(https_only)
            // A key must not follow a redirect to another address.
            .redirect(redirect::Policy::none())
            .connect_timeout(CONNECT)
            .timeout(DEADLINE)
            .build()
            .expect("the options are fixed, and macOS always has its certificates");
        Self(client)
    }

    /// Failures keep only their kind, because a library's text holds the address.
    pub async fn get(
        &self,
        address: &str,
        query: &[(&str, &str)],
        headers: HeaderMap,
    ) -> Result<Reply, WebFailure> {
        let address = if query.is_empty() {
            reqwest::Url::parse(address)
        } else {
            reqwest::Url::parse_with_params(address, query)
        };
        let address = address.map_err(|_| WebFailure::Unusable)?;
        let request = self.0.get(address).headers(headers);
        let mut reply = request.send().await.map_err(category)?;
        let mut body = Vec::new();
        while let Some(chunk) = reply.chunk().await.map_err(category)? {
            body.extend_from_slice(&chunk);
            if body.len() > LARGEST_REPLY {
                return Err(WebFailure::Unusable);
            }
        }
        Ok(Reply {
            status: reply.status(),
            headers: std::mem::take(reply.headers_mut()),
            body,
        })
    }
}

fn category(error: reqwest::Error) -> WebFailure {
    if error.is_timeout() {
        WebFailure::TimedOut
    } else if error.is_connect() || error.is_request() {
        WebFailure::Unreachable
    } else {
        WebFailure::Unusable
    }
}

pub fn header_number(headers: &HeaderMap, name: &str) -> Option<u32> {
    headers.get(name)?.to_str().ok()?.parse().ok()
}

/// Text from the web as one plain line of a sensible length.
pub fn plain(text: &str) -> String {
    const MOST: usize = 80;
    let words = text.split(|letter: char| letter.is_whitespace() || letter.is_control());
    let words: Vec<_> = words.filter(|word| !word.is_empty()).collect();
    words.join(" ").chars().take(MOST).collect()
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::sync::{Arc, Mutex};
    use std::thread;

    /// A web server on this Mac that gives scripted replies to the requests it keeps.
    pub struct Stub {
        pub address: String,
        pub requests: Arc<Mutex<Vec<String>>>,
    }

    impl Stub {
        /// `reply` takes the request and returns a status, more header lines and a body.
        pub fn start(reply: impl Fn(&str) -> (u16, &'static str, String) + Send + 'static) -> Self {
            let listener = TcpListener::bind("127.0.0.1:0").unwrap();
            let address = format!("http://{}", listener.local_addr().unwrap());
            let requests = Arc::new(Mutex::new(Vec::new()));
            let seen = requests.clone();
            thread::spawn(move || {
                for stream in listener.incoming() {
                    let mut stream = stream.unwrap();
                    let mut request = Vec::new();
                    let mut buffer = [0; 4096];
                    while !request.ends_with(b"\r\n\r\n") {
                        match stream.read(&mut buffer).unwrap() {
                            0 => break,
                            read => request.extend_from_slice(&buffer[..read]),
                        }
                    }
                    let request = String::from_utf8(request).unwrap();
                    let (status, headers, body) = reply(&request);
                    seen.lock().unwrap().push(request);
                    let _ = write!(
                        stream,
                        "HTTP/1.1 {status} X\r\n{headers}Content-Length: {}\r\nConnection: close\r\n\r\n{body}",
                        body.len()
                    );
                }
            });
            Self { address, requests }
        }
    }

    #[tokio::test]
    async fn redirects_large_replies_and_plain_http_are_refused() {
        let stub = Stub::start(|request| {
            if request.starts_with("GET /moved") {
                (302, "Location: /other\r\n", String::new())
            } else {
                (200, "", "x".repeat(LARGEST_REPLY + 1))
            }
        });
        let web = Web::without_encryption();
        let get = |path| {
            let (web, address) = (web.clone(), format!("{}{path}", stub.address));
            async move { web.get(&address, &[], HeaderMap::new()).await }
        };
        assert_eq!(get("/moved").await.unwrap().status, StatusCode::FOUND);
        assert_eq!(stub.requests.lock().unwrap().len(), 1);
        assert_eq!(get("/large").await.err(), Some(WebFailure::Unusable));
        let refused = Web::new().get(&stub.address, &[], HeaderMap::new()).await;
        assert!(refused.is_err());
        assert_eq!(stub.requests.lock().unwrap().len(), 2);
    }

    #[test]
    fn text_from_the_web_becomes_one_short_line() {
        assert_eq!(plain(" Bodø/Glimt \n\u{7}FC  "), "Bodø/Glimt FC");
        assert_eq!(plain(&"é".repeat(500)).chars().count(), 80);
    }
}
