mod abi;

use serde_json::{json, Value};

fn dispatch(operation: &str, _: &Value) -> Result<Value, String> {
    match operation {
        "isAvailable" => Ok(json!(false)),
        "authenticate" => Err("Linux lacks a portable strong-biometric-only system authentication prompt for applications.".into()),
        _ => Err("Unknown biometrics operation.".into()),
    }
}
