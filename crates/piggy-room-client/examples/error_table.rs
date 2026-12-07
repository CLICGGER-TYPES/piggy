//! Error mapping snapshot for evidence and UI copy review.

use serde_json::json;

use piggy_room_client::error::ClientErrorCode;

fn main() {
    let rows: Vec<_> = ClientErrorCode::ALL
        .iter()
        .map(|code| {
            json!({
                "code": code.as_str(),
                "zh": code.zh(),
                "en": code.en(),
                "retryable": code.retryable(),
            })
        })
        .collect();
    println!(
        "{}",
        serde_json::to_string_pretty(&rows).expect("serialize error table")
    );
}
