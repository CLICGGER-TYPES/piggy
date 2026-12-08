//! Calling the pig back from an activity before switching to another one.
//!
//! The old client refunds what the unfinished activity had already paid for:
//! study tuition, interest-course fee, and travel cost. Work pays nothing for
//! a half-finished shift; fishing returns bait (handled by the fishing page).

use serde_json::{Value, json};

use crate::save::NativeSave;
use crate::{interests::interest_by_key, school::stage_by_key, travel::trip_by_key};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CallOff {
    pub kind: String,
    pub label: String,
    pub refund: i64,
}

/// Clear `pig.activity` and refund the unused cost. Returns `None` when idle.
pub fn call_off(save: &mut NativeSave) -> Option<CallOff> {
    let activity = save.pig.get("activity")?.clone();
    if activity.is_null() {
        return None;
    }
    let kind = activity
        .get("kind")
        .and_then(Value::as_str)
        .unwrap_or("activity")
        .to_string();
    let label = activity
        .get("label")
        .and_then(Value::as_str)
        .unwrap_or(&kind)
        .to_string();
    let refund = match kind.as_str() {
        "study" => activity
            .get("stage")
            .and_then(Value::as_str)
            .and_then(stage_by_key)
            .map(|stage| stage.tuition)
            .unwrap_or(0),
        "interest" => activity
            .get("key")
            .and_then(Value::as_str)
            .and_then(interest_by_key)
            .map(|interest| interest.cost)
            .unwrap_or(0),
        "trip" | "travel" => activity
            .get("cost")
            .and_then(Value::as_i64)
            .or_else(|| {
                activity
                    .get("key")
                    .and_then(Value::as_str)
                    .and_then(trip_by_key)
                    .map(|trip| trip.cost)
            })
            .unwrap_or(0),
        _ => 0,
    };
    if let Some(pig) = save.pig.as_object_mut() {
        pig.insert("activity".to_string(), Value::Null);
    }
    if refund > 0
        && let Some(owner) = save.owner.as_object_mut()
    {
        let coins = owner.get("coins").and_then(Value::as_i64).unwrap_or(0);
        owner.insert("coins".to_string(), json!(coins + refund));
    }
    Some(CallOff {
        kind,
        label,
        refund,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn save(activity: Value) -> NativeSave {
        let mut save = NativeSave::empty();
        save.owner = json!({"coins": 100});
        save.pig = json!({"activity": activity});
        save
    }

    #[test]
    fn idle_call_off_is_a_noop() {
        let mut save = save(Value::Null);
        assert!(call_off(&mut save).is_none());
        assert_eq!(save.owner["coins"], 100);
    }

    #[test]
    fn study_and_interest_refund_their_fee() {
        let mut study = save(
            json!({"kind":"study","key":"chinese","stage":"primary","label":"语文（小学第 1 节）"}),
        );
        let result = call_off(&mut study).unwrap();
        assert_eq!(result.refund, 10);
        assert_eq!(study.owner["coins"], 110);
        assert_eq!(study.pig["activity"], Value::Null);

        let mut interest = save(json!({"kind":"interest","key":"photography","label":"兴趣·摄影"}));
        let result = call_off(&mut interest).unwrap();
        assert_eq!(result.refund, 40);
        assert_eq!(interest.owner["coins"], 140);
    }

    #[test]
    fn work_has_no_refund_and_trip_refunds_cost() {
        let mut work = save(json!({"kind":"work","key":"bricks","label":"搬砖"}));
        assert_eq!(call_off(&mut work).unwrap().refund, 0);
        assert_eq!(work.owner["coins"], 100);

        let mut trip = save(json!({"kind":"trip","key":"park","label":"公园","cost":12}));
        assert_eq!(call_off(&mut trip).unwrap().refund, 12);
        assert_eq!(trip.owner["coins"], 112);
    }
}
