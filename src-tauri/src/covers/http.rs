use std::io::Read;
use std::time::Duration;

pub const MAX_IMAGE_BYTES: u64 = 10 * 1024 * 1024;

#[derive(Debug, thiserror::Error)]
pub enum HttpError {
    #[error("status {0}")]
    Status(u16),
    #[error("response is too large")]
    TooLarge,
    #[error("network: {0}")]
    Network(String),
    #[error("timeout")]
    Timeout,
}

pub trait HttpClient: Send + Sync {
    fn get(&self, url: &str, max_bytes: u64) -> Result<Vec<u8>, HttpError>;
}

pub struct UreqClient {
    agent: ureq::Agent,
}

impl UreqClient {
    pub fn new() -> Self {
        let config = ureq::Agent::config_builder()
            .timeout_global(Some(Duration::from_secs(10)))
            .tls_config(
                ureq::tls::TlsConfig::builder()
                    .provider(ureq::tls::TlsProvider::NativeTls)
                    .build(),
            )
            .build();
        Self {
            agent: config.into(),
        }
    }
}

impl Default for UreqClient {
    fn default() -> Self {
        Self::new()
    }
}

impl HttpClient for UreqClient {
    fn get(&self, url: &str, max_bytes: u64) -> Result<Vec<u8>, HttpError> {
        let mut response = self
            .agent
            .get(url)
            .call()
            .map_err(|err| match err {
                ureq::Error::StatusCode(code) => HttpError::Status(code),
                ureq::Error::Timeout(_) => HttpError::Timeout,
                other => HttpError::Network(other.to_string()),
            })?;

        if let Some(length) = response
            .headers()
            .get("content-length")
            .and_then(|value| value.to_str().ok())
            .and_then(|value| value.parse::<u64>().ok())
        {
            if length > max_bytes {
                return Err(HttpError::TooLarge);
            }
        }

        let mut body = Vec::new();
        response
            .body_mut()
            .as_reader()
            .take(max_bytes + 1)
            .read_to_end(&mut body)
            .map_err(|err| HttpError::Network(err.to_string()))?;
        if body.len() as u64 > max_bytes {
            return Err(HttpError::TooLarge);
        }
        Ok(body)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::thread;

    fn serve_once(status: &str, body: &[u8], content_length: Option<usize>) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let status = status.to_string();
        let body = body.to_vec();
        thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut request = [0_u8; 2048];
            let _ = stream.read(&mut request);
            let length = content_length.unwrap_or(body.len());
            let response = format!(
                "HTTP/1.1 {status}\r\nContent-Length: {length}\r\nConnection: close\r\n\r\n"
            );
            stream.write_all(response.as_bytes()).unwrap();
            stream.write_all(&body).unwrap();
        });
        format!("http://{address}/cover.jpg")
    }

    #[test]
    fn fetches_a_body_from_a_local_server() {
        let url = serve_once("200 OK", b"cover-bytes", None);
        let body = UreqClient::new().get(&url, 1024).unwrap();
        assert_eq!(body, b"cover-bytes");
    }

    #[test]
    fn maps_404_to_status() {
        let url = serve_once("404 Not Found", b"", None);
        let error = UreqClient::new().get(&url, 1024).unwrap_err();
        assert!(matches!(error, HttpError::Status(404)), "{error}");
    }

    #[test]
    fn rejects_a_body_over_the_limit() {
        let url = serve_once("200 OK", b"0123456789", None);
        let error = UreqClient::new().get(&url, 5).unwrap_err();
        assert!(matches!(error, HttpError::TooLarge), "{error}");
    }
}
