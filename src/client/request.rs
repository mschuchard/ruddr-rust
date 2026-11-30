//! # Request
//!
//! `client::request` consists of functions for constructing and executing requests against the Ruddr API.
use log;
use reqwest::Url;

// request struct for composing request structures
#[derive(Debug)]
pub(super) struct Request {
    url: Url,
}

impl Request {
    // request constructor with base url, endpoint and params
    pub(super) fn new(base_url: &Url, endpoint: &str, params: Option<&[(&str, &str)]>) -> Self {
        // validate endpoint is not empty
        assert!(!endpoint.is_empty(), "endpoint must not be empty");

        // construct the request URL with the given base url, endpoint, and optional query parameters
        let mut url = base_url
            .join(endpoint)
            .expect("endpoint could not be joined to base url");
        match params {
            // append the encoded parameters to the url based on endpoint
            Some(params) => {
                log::debug!("request endpoint is {endpoint} and params is {params:?}");
                url.query_pairs_mut().extend_pairs(params);
            }
            None => {
                // construct only endpoint because no params
                log::debug!("request endpoint is {endpoint} and params is empty");
            }
        }
        Self { url }
    }

    // execute get request with client
    pub(super) async fn get(
        &self,
        client: &reqwest::Client,
    ) -> Result<reqwest::Response, reqwest::Error> {
        // execute request and receive response
        log::debug!("initiating GET request at {}", self.url);
        let response = client.get(self.url.as_str()).send().await?;

        log::debug!("response received for GET request");
        Ok(response)
    }
}

#[cfg(test)]
mod tests;
