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

use strum::IntoEnumIterator;

use crate::config::Config;
use crate::control::pid_controller::PidController;
use crate::enums::PidValve;
use crate::event_queue::EventQueue;

pub struct ControlLoop {
    // Configuration
    pub config: Config,
    // Events to publish
    pub event_queue: EventQueue,
    // PID controller
    pub pid_controller: PidController,
}

impl Default for ControlLoop {
    fn default() -> Self {
        Self::new()
    }
}

impl ControlLoop {
    /// Creates a new `ControlLoop` instance.
    ///
    /// # Returns
    /// A new instance of `ControlLoop`.
    pub fn new() -> Self {
        Self {
            config: Config::new(),
            event_queue: EventQueue::new(),

            pid_controller: PidController::new(),
        }
    }

    /// Sets the default valves with the given setpoints.
    ///
    /// # Notes
    /// Based on the svi_ValvesCommandGenerator.vi in dynalene_system LabVIEW
    /// project, the default condition is to set all PID valves. The CMV20 Loop
    /// must be run always to ensure proper heat dissipation.
    ///
    /// For the other sub-mode under the Engineering mode, I do not think the
    /// logic is implemented completely in this vi.
    ///
    /// # Arguments
    /// * `setpoints` - A slice of setpoints corresponding to each valve. The
    ///   order of the valves is the same as the `PidValve` enum.
    ///
    /// # Returns
    /// Ok if all setpoints were successfully set. Err otherwise with an error
    /// message.
    pub fn set_default_valves(&mut self, setpoints: &[f64]) -> Result<(), String> {
        for (valve, &setpoint) in PidValve::iter().zip(setpoints.iter()) {
            self.pid_controller.set_setpoint(
                &self.config.pids,
                self.config.pid_output_limit,
                valve,
                setpoint,
            )?
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use strum::IntoEnumIterator;

    use crate::enums::PidValve;

    #[test]
    fn test_new() {
        let control_loop = ControlLoop::new();

        for valve in PidValve::iter() {
            assert!(control_loop.pid_controller.valves[&valve].is_none());
        }
    }

    #[test]
    fn test_set_default_valves() {
        let mut control_loop = ControlLoop::new();
        let setpoints = vec![1.0; PidValve::iter().count()];

        assert!(control_loop.set_default_valves(&setpoints).is_ok());
    }
}
