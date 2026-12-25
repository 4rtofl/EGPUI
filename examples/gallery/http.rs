// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The demos' photos come from Unsplash's URLs, and GPUI brings no HTTP client (its default fetches nothing).
//! The gallery fetches them with the system's `curl`, so that EGPUI itself depends on no HTTP client.

use std::{future::Future, pin::Pin, process::Command};

use anyhow::{Result, anyhow};
use gpui::http_client::{AsyncBody, HttpClient, Request, Response, Url, http::HeaderValue};

pub struct Curl;

impl HttpClient for Curl {
    fn user_agent(&self) -> Option<&HeaderValue> {
        None
    }

    fn proxy(&self) -> Option<&Url> {
        None
    }

    fn send(&self, request: Request<AsyncBody>) -> Pin<Box<dyn Future<Output = Result<Response<AsyncBody>>> + Send>> {
        let uri = request.uri().to_string();
        // GPUI loads images on its background threads, so blocking one here until curl ends is fine.
        Box::pin(async move {
            let output = Command::new("curl")
                .args([
                    "--silent",
                    "--show-error",
                    "--fail",
                    "--location",
                    "--proto",
                    "=http,https",
                ])
                .args(["--max-time", "30", "--", &uri])
                .output()?;
            if !output.status.success() {
                return Err(anyhow!(
                    "curl {uri}: {}",
                    String::from_utf8_lossy(&output.stderr).trim()
                ));
            }
            Ok(Response::builder().status(200).body(AsyncBody::from(output.stdout))?)
        })
    }
}
