use std::{
    collections::hash_map::DefaultHasher,
    hash::{Hash, Hasher},
    sync::Mutex,
    time::Duration,
};

use reqwest::{blocking::Client, StatusCode};

use super::KimiError;
pub use crate::providers::http::JsonResponse as EndpointResponse;
use crate::providers::http::{self, HttpError};

const USAGES_PATH: &str = "/coding/v1/usages";
// International first, then China, per https://www.kimi.com/code/docs/en/.
const HOSTS: [&str; 2] = ["https://api.kimi.ai", "https://api.kimi.com"];

pub struct KimiClient {
    client: Client,
    hosts: Vec<String>,
    // Fingerprint of the key and index of the host that accepted it last.
    working: Mutex<Option<(u64, usize)>>,
}

fn fingerprint(api_key: &str) -> u64 {
    let mut hasher = DefaultHasher::new();
    api_key.hash(&mut hasher);
    hasher.finish()
}

fn is_auth_rejection(status: StatusCode) -> bool {
    matches!(status, StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN)
}

impl KimiClient {
    pub fn new() -> Result<Self, KimiError> {
        Self::with_hosts(&HOSTS, Duration::from_secs(15))
    }

    fn with_hosts(hosts: &[&str], timeout: Duration) -> Result<Self, KimiError> {
        Ok(Self {
            client: http::client(timeout).map_err(|_| KimiError::ConnectionFailed)?,
            hosts: hosts.iter().map(|host| (*host).to_owned()).collect(),
            working: Mutex::new(None),
        })
    }

    pub fn fetch(&self, api_key: &str) -> Result<EndpointResponse, KimiError> {
        let key = fingerprint(api_key);
        let preferred = match *self.working.lock().unwrap() {
            Some((known, index)) if known == key => index,
            _ => 0,
        };
        let mut rejected = None;
        for offset in 0..self.hosts.len() {
            let index = (preferred + offset) % self.hosts.len();
            let response = match self.fetch_from(&self.hosts[index], api_key) {
                Ok(response) => response,
                // A timeout already spent the full wait, so only a fast failure tries the next host.
                Err(HttpError::Transport { timed_out: false }) => continue,
                Err(error) => return Err(kimi_error(error)),
            };
            if !is_auth_rejection(response.status) {
                if response.status.is_success() {
                    *self.working.lock().unwrap() = Some((key, index));
                }
                return Ok(response);
            }
            rejected.get_or_insert(response);
        }
        // A rejection from a reachable host says more than an unreachable one.
        rejected.ok_or(KimiError::ConnectionFailed)
    }

    fn fetch_from(&self, host: &str, api_key: &str) -> Result<EndpointResponse, HttpError> {
        let request = http::bearer_get(&self.client, &format!("{host}{USAGES_PATH}"), api_key);
        http::send(request, "kimi usages")
    }
}

fn kimi_error(error: HttpError) -> KimiError {
    match error {
        HttpError::Transport { .. } => KimiError::ConnectionFailed,
        HttpError::UnreadableBody(_) => KimiError::InvalidResponse,
    }
}

#[cfg(test)]
impl KimiClient {
    pub fn for_test(url: &str, timeout: Duration) -> Self {
        Self::with_hosts(&[url], timeout).unwrap()
    }

    pub fn for_test_hosts(hosts: &[&str], timeout: Duration) -> Self {
        Self::with_hosts(hosts, timeout).unwrap()
    }
}
