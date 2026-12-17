// SPDX-License-Identifier: MIT
//! The JSON the official login site answers with once a sign-in ends.
use super::SessionToken;

#[derive(Debug, PartialEq, Eq)]
pub(super) enum PageResult {
    Success {
        token: SessionToken,
        kind: &'static str,
        age: i32,
    },
    Closed,
    Unlinked,
    Failed,
}

/// Port of the native validate-page parser (5.59 `0x141094470`). A page
/// without a `status` is an ordinary page.
pub(super) fn page_result(text: &str) -> Option<PageResult> {
    let json: serde_json::Value = serde_json::from_str(text.trim()).ok()?;
    let status = json.get("status")?.as_str()?;
    let token = json.get("token").and_then(|value| value.as_str());
    let kind = match json.get("accountType").and_then(|value| value.as_str()) {
        Some("google") => "google",
        Some("apple") => "apple",
        Some("ubiconnect") => "ubiconnect",
        _ => "growtopia",
    };
    Some(match status {
        "success" => match token {
            Some(token)
                if !token.is_empty()
                    && token.len() <= 4096
                    && !token.contains(['|', '\n', '\r', '\0']) =>
            {
                PageResult::Success {
                    token: SessionToken::new(token),
                    kind,
                    age: json
                        .get("accountAge")
                        .and_then(|value| value.as_i64())
                        .and_then(|age| i32::try_from(age).ok())
                        .unwrap_or(2),
                }
            }
            _ => PageResult::Failed,
        },
        "close" => PageResult::Closed,
        "unlinked" => PageResult::Unlinked,
        _ => PageResult::Failed,
    })
}
