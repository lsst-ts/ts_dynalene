// This file is part of ts_dynalene.
//
// Developed for the Vera C. Rubin Observatory Systems.
// This product includes software developed by the LSST Project
// (https://www.lsst.org).
// See the COPYRIGHT file at the top-level directory of this distribution
// for details of code ownership.
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU General Public License for more details.
//
// You should have received a copy of the GNU General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.

use serde_json::{Value, json};

use crate::enums::CommandStatus;

/// Convert Celsius temperature to Fahrenheit.
///
/// # Arguments
/// * `celsius` - The temperature in degrees Celsius.
///
/// # Returns
/// The temperature converted to degrees Fahrenheit.
pub fn celsius_to_fahrenheit(celsius: f32) -> f32 {
    celsius * 9.0 / 5.0 + 32.0
}

/// Convert Fahrenheit temperature to Celsius.
///
/// # Arguments
/// * `fahrenheit` - The temperature in degrees Fahrenheit.
///
/// # Returns
/// The temperature converted to degrees Celsius.
pub fn fahrenheit_to_celsius(fahrenheit: f32) -> f32 {
    (fahrenheit - 32.0) * 5.0 / 9.0
}

/// Acknowledge the command.
///
/// # Arguments
/// * `command_name` - Name of the command.
/// * `command_status` - Command status.
/// * `sequence_id` - Sequence ID.
/// * `fail_reason` - Optional reason for failure if the command failed.
///
/// # Returns
/// Acknowledged command.
pub fn acknowledge_command(
    command_name: Option<&str>,
    command_status: CommandStatus,
    sequence_id: i64,
    fail_reason: Option<&str>,
) -> Value {
    let mut ack: Value = json!({
        "id": command_name.unwrap_or(""),
        "state": command_status.as_ref().to_lowercase(),
        "sequence_id": sequence_id,
    });

    if (command_status == CommandStatus::NoAck) || (command_status == CommandStatus::Fail) {
        ack["fail_reason"] = json!(fail_reason.unwrap_or("Unknown reason."));
    }

    ack
}

/// Get the message name.
///
/// # Arguments
/// * `message` - Message that should have the "id" field.
///
/// # Returns
/// Message name. Return an empty string if the name is not found.
pub fn get_message_name(message: &Value) -> String {
    match message["id"].as_str() {
        Some(id) => String::from(id),
        None => String::new(),
    }
}

/// Get the message sequence ID.
///
/// # Arguments
/// * `message` - Message.
///
/// # Returns
/// Message sequence ID. Return -1 if the sequence ID is not found.
pub fn get_message_sequence_id(message: &Value) -> i64 {
    message["sequence_id"].as_i64().unwrap_or(-1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_celsius_to_fahrenheit() {
        assert_eq!(celsius_to_fahrenheit(0.0), 32.0);
        assert_eq!(celsius_to_fahrenheit(100.0), 212.0);
        assert_eq!(celsius_to_fahrenheit(-40.0), -40.0);
    }

    #[test]
    fn test_fahrenheit_to_celsius() {
        assert_eq!(fahrenheit_to_celsius(32.0), 0.0);
        assert_eq!(fahrenheit_to_celsius(212.0), 100.0);
        assert_eq!(fahrenheit_to_celsius(-40.0), -40.0);
    }

    #[test]
    fn test_acknowledge_command() {
        assert_eq!(
            acknowledge_command(Some("cmd_test"), CommandStatus::Success, 1, None),
            json!({"id": "cmd_test", "state": "success", "sequence_id": 1})
        );
        assert_eq!(
            acknowledge_command(None, CommandStatus::Success, 1, None),
            json!({"id": "", "state": "success", "sequence_id": 1})
        );

        assert_eq!(
            acknowledge_command(
                Some("cmd_test"),
                CommandStatus::Fail,
                2,
                Some("Command failed.")
            ),
            json!({"id": "cmd_test", "state": "fail", "sequence_id": 2, "fail_reason": "Command failed."})
        );
        assert_eq!(
            acknowledge_command(None, CommandStatus::Fail, 2, None),
            json!({"id": "", "state": "fail", "sequence_id": 2, "fail_reason": "Unknown reason."})
        );

        assert_eq!(
            acknowledge_command(Some("cmd_test"), CommandStatus::Ack, 3, None),
            json!({"id": "cmd_test", "state": "ack", "sequence_id": 3})
        );
        assert_eq!(
            acknowledge_command(None, CommandStatus::Ack, 3, None),
            json!({"id": "", "state": "ack", "sequence_id": 3})
        );

        assert_eq!(
            acknowledge_command(
                Some("cmd_test"),
                CommandStatus::NoAck,
                4,
                Some("Unknown command.")
            ),
            json!({"id": "cmd_test", "state": "noack", "sequence_id": 4, "fail_reason": "Unknown command."})
        );
        assert_eq!(
            acknowledge_command(None, CommandStatus::NoAck, 4, None),
            json!({"id": "", "state": "noack", "sequence_id": 4, "fail_reason": "Unknown reason."})
        );
    }

    #[test]
    fn test_get_message_name() {
        // There is the "id" field.
        assert_eq!(get_message_name(&json!({"id": "cmd_test"})), "cmd_test");
        assert_eq!(get_message_name(&json!({"id": 1})), "");

        // There is no "id" field.
        assert_eq!(get_message_name(&json!({})), "");
        assert_eq!(get_message_name(&json!({"test": 1})), "");
    }

    #[test]
    fn test_get_message_sequence_id() {
        // There is the "sequence_id" field.
        assert_eq!(get_message_sequence_id(&json!({"sequence_id": 1})), 1);
        assert_eq!(get_message_sequence_id(&json!({"sequence_id": 1.0})), -1);

        // There is no "sequence_id" field.
        assert_eq!(get_message_sequence_id(&json!({})), -1);
        assert_eq!(get_message_sequence_id(&json!({"test": 1})), -1);
    }
}
