use std::{
    io::{ErrorKind, Read, Write},
    net::{Shutdown, TcpListener, TcpStream},
    sync::{Arc, Mutex},
    thread,
    time::{Duration, Instant},
};

pub const TIMEOUT_TEST_CLIENT_LIMIT: Duration = Duration::from_millis(100);

const SILENT_SERVER_LIFETIME: Duration = Duration::from_secs(30);
const SERVER_LIFETIME: Duration = Duration::from_secs(20);

pub struct Response {
    status: u16,
    headers: Vec<(String, String)>,
    body: String,
}

impl Response {
    /// A JSON response unless a `Content-Type` header is added.
    pub fn new(status: u16, body: impl Into<String>) -> Self {
        Self {
            status,
            headers: Vec::new(),
            body: body.into(),
        }
    }

    pub fn header(mut self, name: &str, value: &str) -> Self {
        self.headers.push((name.to_owned(), value.to_owned()));
        self
    }
}

/// A loopback server that handles one request per connection. Each
/// recorded request is its full text: head, blank line, and body.
pub struct FakeServer {
    pub url: String,
    requests: Arc<Mutex<Vec<String>>>,
    expected: usize,
    worker: thread::JoinHandle<()>,
}

impl FakeServer {
    pub fn requests(&self) -> Vec<String> {
        self.requests.lock().unwrap().clone()
    }

    /// Waits until the server has handled `expected` requests, then returns them.
    pub fn finish(self) -> Vec<String> {
        self.worker
            .join()
            .expect("fake HTTP server should not panic");
        let requests = self.requests.lock().unwrap().clone();
        assert_eq!(
            requests.len(),
            self.expected,
            "fake HTTP server should receive every expected request"
        );
        requests
    }
}

/// Answers up to `expected` requests with `respond`, in arrival order.
pub fn serve(
    expected: usize,
    mut respond: impl FnMut(&str) -> Response + Send + 'static,
) -> FakeServer {
    serve_with(expected, move |request| Some(respond(request)))
}

/// Reads up to `expected` requests and closes each connection unanswered.
pub fn serve_hangup(expected: usize) -> FakeServer {
    serve_with(expected, |_| None)
}

/// A loopback URL whose port refuses connections.
pub fn dead_url() -> String {
    let listener = TcpListener::bind("127.0.0.1:0").expect("mock HTTP listener should bind");
    format!(
        "http://{}",
        listener
            .local_addr()
            .expect("mock listener should have an address")
    )
}

pub fn serve_once(status: u16, headers: &[(&str, &str)], body: &str) -> String {
    let response = headers
        .iter()
        .fold(Response::new(status, body), |response, (name, value)| {
            response.header(name, value)
        });
    let mut response = Some(response);
    serve(1, move |_| response.take().unwrap()).url
}

/// Accepts one connection and never answers. The client timeout always
/// fires first; the server thread ends when the client drops the socket,
/// or after `SILENT_SERVER_LIFETIME` at the latest.
pub fn serve_silent() -> String {
    let listener = TcpListener::bind("127.0.0.1:0").expect("mock HTTP listener should bind");
    let address = listener
        .local_addr()
        .expect("mock listener should have an address");

    thread::spawn(move || {
        let Ok((mut stream, _)) = listener.accept() else {
            return;
        };
        let _ = stream.set_read_timeout(Some(SILENT_SERVER_LIFETIME));
        let mut buffer = [0_u8; 4096];
        // Read and discard until the peer closes (Ok(0)) or the lifetime ends.
        while matches!(stream.read(&mut buffer), Ok(read) if read > 0) {}
    });

    format!("http://{address}")
}

fn serve_with(
    expected: usize,
    mut respond: impl FnMut(&str) -> Option<Response> + Send + 'static,
) -> FakeServer {
    let listener = TcpListener::bind("127.0.0.1:0").expect("mock HTTP listener should bind");
    listener
        .set_nonblocking(true)
        .expect("mock listener should become non-blocking");
    let url = format!(
        "http://{}",
        listener
            .local_addr()
            .expect("mock listener should have an address")
    );
    let requests = Arc::new(Mutex::new(Vec::new()));
    let recorded = requests.clone();
    let worker = thread::spawn(move || {
        let deadline = Instant::now() + SERVER_LIFETIME;
        let mut handled = 0;
        while handled < expected && Instant::now() < deadline {
            let mut stream = match listener.accept() {
                Ok((stream, _)) => stream,
                Err(error) if error.kind() == ErrorKind::WouldBlock => {
                    thread::sleep(Duration::from_millis(5));
                    continue;
                }
                Err(_) => continue,
            };
            let _ = stream.set_nonblocking(false);
            let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
            let request = read_request(&mut stream);
            // Skip connections that close before sending a request line.
            if !request
                .lines()
                .next()
                .is_some_and(|line| line.split_whitespace().count() >= 3)
            {
                continue;
            }
            recorded.lock().unwrap().push(request.clone());
            handled += 1;
            if let Some(response) = respond(&request) {
                write_response(&mut stream, &response);
            }
        }
    });
    FakeServer {
        url,
        requests,
        expected,
        worker,
    }
}

fn read_request(stream: &mut impl Read) -> String {
    let mut bytes = Vec::new();
    let mut chunk = [0_u8; 4096];
    loop {
        match stream.read(&mut chunk) {
            Ok(0) | Err(_) => break,
            Ok(read) => bytes.extend_from_slice(&chunk[..read]),
        }
        let Some(head_end) = bytes.windows(4).position(|window| window == b"\r\n\r\n") else {
            continue;
        };
        let content_length = String::from_utf8_lossy(&bytes[..head_end])
            .lines()
            .find_map(|line| {
                let (name, value) = line.split_once(':')?;
                name.eq_ignore_ascii_case("content-length")
                    .then(|| value.trim().parse::<usize>().ok())
                    .flatten()
            })
            .unwrap_or(0);
        if bytes.len() >= head_end + 4 + content_length {
            break;
        }
    }
    String::from_utf8_lossy(&bytes).into_owned()
}

fn write_response(stream: &mut TcpStream, response: &Response) {
    let reason = match response.status {
        200 => "OK",
        400 => "Bad Request",
        401 => "Unauthorized",
        403 => "Forbidden",
        429 => "Too Many Requests",
        _ => "Test Response",
    };
    let mut head = format!(
        "HTTP/1.1 {} {reason}\r\nContent-Length: {}\r\nConnection: close\r\n",
        response.status,
        response.body.len()
    );
    if !response
        .headers
        .iter()
        .any(|(name, _)| name.eq_ignore_ascii_case("content-type"))
    {
        head.push_str("Content-Type: application/json\r\n");
    }
    for (name, value) in &response.headers {
        head.push_str(&format!("{name}: {value}\r\n"));
    }
    let _ = stream.write_all(format!("{head}\r\n{}", response.body).as_bytes());
    let _ = stream.shutdown(Shutdown::Write);
}
