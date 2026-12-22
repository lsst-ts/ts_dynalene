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

use pid::{ControlOutput, Pid};
use std::collections::HashMap;
use strum::IntoEnumIterator;

use crate::enums::PidValve;

// Key of the PID limits in the configuration
const KEY_LIMITS: &str = "limits";

#[derive(Default)]
pub struct PidController {
    // Valves and their PID controllers. They need to be `None` initially
    // because we do not know the setpoints at the time of initialization.
    // In addition, they can be `None` if we control the valves directly
    // without the PID controllers.
    pub valves: HashMap<PidValve, Option<Pid<f64>>>,
}

impl PidController {
    /// Creates a new `PidController` instance without any PID controller.
    ///
    /// # Returns
    /// A new instance of `PidController`.
    pub fn new() -> Self {
        Self {
            valves: PidValve::iter().map(|valve| (valve, None)).collect(),
        }
    }

    /// Instantiates the PID controller of the specified valve with the
    /// setpoint and gains/limits in the configuration.
    ///
    /// # Arguments
    /// * `parameters` - PID parameters that has the PID gains and limits.
    /// * `output_limit` - Output limit for the PID controller.
    /// * `valve` - Valve of the control loop.
    /// * `setpoint` - Setpoint of the control loop.
    ///
    /// # Returns
    /// Ok if the PID controller is instantiated, Err otherwise with an error
    /// message.
    pub fn set_setpoint(
        &mut self,
        parameters: &HashMap<String, Vec<f64>>,
        output_limit: f64,
        valve: PidValve,
        setpoint: f64,
    ) -> Result<(), String> {
        if let (Some(gains), Some(limits)) =
            (parameters.get(valve.as_ref()), parameters.get(KEY_LIMITS))
        {
            let mut pid = Pid::new(setpoint, output_limit);
            pid.p(gains[0], limits[0])
                .i(gains[1], limits[1])
                .d(gains[2], limits[2]);

            self.valves.insert(valve, Some(pid));

            Ok(())
        } else {
            Err(format!("PID gains or limits for {:?} not found.", valve))
        }
    }

    /// Resets all PID controllers.
    pub fn reset_all(&mut self) {
        for valve in PidValve::iter() {
            self.reset(valve);
        }
    }

    /// Resets the PID controller for the specified valve.
    ///
    /// # Arguments
    /// * `valve` - Valve of the control loop.
    pub fn reset(&mut self, valve: PidValve) {
        self.valves.insert(valve, None);
    }

    /// Update the gains of the PID controller for the specified valve. The
    /// limits in the configuration are used.
    ///
    /// # Arguments
    /// * `valve` - Valve of the control loop.
    /// * `parameters` - PID parameters that have the PID gains and limits.
    /// * `kp` - Proportional gain.
    /// * `ki` - Integral gain.
    /// * `kd` - Derivative gain.
    ///
    /// # Returns
    /// Ok if the gains are updated, Err otherwise with an error message.
    pub fn update_gains(
        &mut self,
        valve: PidValve,
        parameters: &HashMap<String, Vec<f64>>,
        kp: f64,
        ki: f64,
        kd: f64,
    ) -> Result<(), String> {
        if let (Some(Some(pid)), Some(limits)) =
            (self.valves.get_mut(&valve), parameters.get(KEY_LIMITS))
        {
            pid.p(kp, limits[0]).i(ki, limits[1]).d(kd, limits[2]);

            Ok(())
        } else {
            Err(format!(
                "PID controller or limits for {:?} not found.",
                valve
            ))
        }
    }

    /// Update the setpoint of the PID controller for the specified valve.
    ///
    /// # Arguments
    /// * `valve` - Valve of the control loop.
    /// * `setpoint` - New setpoint for the PID controller.
    ///
    /// # Returns
    /// Ok if the setpoint is updated, Err otherwise with an error message.
    pub fn update_setpoint(&mut self, valve: PidValve, setpoint: f64) -> Result<(), String> {
        if let Some(Some(pid)) = self.valves.get_mut(&valve) {
            pid.setpoint = setpoint;

            Ok(())
        } else {
            Err(format!("PID controller for {:?} not found.", valve))
        }
    }

    /// Steps the PID controller for the specified valve with the given
    /// measurement.
    ///
    /// # Notes
    /// This function needs to be called periodically to have a consistent
    /// delta time between steps.
    ///
    /// # Arguments
    /// * `valve` - Valve of the control loop.
    /// * `measurement` - Current measurement of the process variable.
    ///
    /// # Returns
    /// Some(ControlOutput) if the PID controller exists, None otherwise.
    pub fn step_value(&mut self, valve: PidValve, measurement: f64) -> Option<ControlOutput<f64>> {
        if let Some(Some(pid)) = self.valves.get_mut(&valve) {
            Some(pid.next_control_output(measurement))
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use approx::assert_relative_eq;

    use crate::config::Config;

    const EPSILON: f64 = 1e-7;

    fn valve_plant_update(gain: f64, previous_measurement: f64, input: f64) -> f64 {
        // Use a simple first-order plant model for the valve.
        previous_measurement + gain * input
    }

    #[test]
    fn test_new() {
        let pid_controller = PidController::new();

        assert_eq!(pid_controller.valves.len(), PidValve::iter().count());
        for valve in PidValve::iter() {
            assert!(pid_controller.valves[&valve].is_none());
        }
    }

    #[test]
    fn test_set_setpoint() {
        let mut pid_controller = PidController::new();
        let mut config = Config::new();
        config.pid_output_limit = 3.0;
        config.pids.insert(
            String::from(PidValve::Cmv1.as_ref()),
            vec![11.0, 22.0, 33.0],
        );
        config
            .pids
            .insert(String::from(KEY_LIMITS), vec![10.0, 20.0, 30.0]);

        assert!(
            pid_controller
                .set_setpoint(&config.pids, config.pid_output_limit, PidValve::Cmv1, 15.0)
                .is_ok()
        );

        // Gains and limits come from the configuration.
        let pid = pid_controller.valves[&PidValve::Cmv1].as_ref().unwrap();

        assert_eq!(pid.setpoint, 15.0);

        assert_eq!(pid.output_limit, config.pid_output_limit);
        assert_eq!(pid.kp, config.pids[PidValve::Cmv1.as_ref()][0]);
        assert_eq!(pid.ki, config.pids[PidValve::Cmv1.as_ref()][1]);
        assert_eq!(pid.kd, config.pids[PidValve::Cmv1.as_ref()][2]);
        assert_eq!(pid.p_limit, config.pids[KEY_LIMITS][0]);
        assert_eq!(pid.i_limit, config.pids[KEY_LIMITS][1]);
        assert_eq!(pid.d_limit, config.pids[KEY_LIMITS][2]);

        assert!(pid_controller.valves[&PidValve::Cmv2].is_none());
    }

    #[test]
    fn test_set_setpoint_error() {
        let mut pid_controller = PidController::new();

        // No gains.
        let mut config = Config::new();
        config.pids.remove(PidValve::Cmv1.as_ref());

        assert!(
            pid_controller
                .set_setpoint(&config.pids, config.pid_output_limit, PidValve::Cmv1, 15.0)
                .is_err()
        );

        // No limits.
        let mut config = Config::new();
        config.pids.remove(KEY_LIMITS);

        assert!(
            pid_controller
                .set_setpoint(&config.pids, config.pid_output_limit, PidValve::Cmv2, 15.0)
                .is_err()
        );
        assert!(pid_controller.valves[&PidValve::Cmv2].is_none());
    }

    #[test]
    fn test_reset_all() {
        let mut pid_controller = PidController::new();
        let config = Config::new();

        for valve in PidValve::iter() {
            let _ = pid_controller.set_setpoint(&config.pids, config.pid_output_limit, valve, 15.0);
            assert!(pid_controller.valves[&valve].is_some());
        }

        pid_controller.reset_all();

        for valve in PidValve::iter() {
            assert!(pid_controller.valves[&valve].is_none());
        }
    }

    #[test]
    fn test_reset() {
        let mut pid_controller = PidController::new();
        let config = Config::new();

        let _ = pid_controller.set_setpoint(
            &config.pids,
            config.pid_output_limit,
            PidValve::Cmv1,
            15.0,
        );

        assert!(pid_controller.valves[&PidValve::Cmv1].is_some());

        pid_controller.reset(PidValve::Cmv1);

        assert!(pid_controller.valves[&PidValve::Cmv1].is_none());
    }

    #[test]
    fn test_update_gains() {
        let mut pid_controller = PidController::new();
        let mut config = Config::new();

        // No PID controller yet.
        assert!(
            pid_controller
                .update_gains(PidValve::Cmv1, &config.pids, 2.0, 1.0, 0.5)
                .is_err()
        );

        // Set up the PID controller for CMV1.
        let _ = pid_controller.set_setpoint(
            &config.pids,
            config.pid_output_limit,
            PidValve::Cmv1,
            15.0,
        );
        config
            .pids
            .insert(String::from(KEY_LIMITS), vec![50.0, 60.0, 70.0]);

        assert!(
            pid_controller
                .update_gains(PidValve::Cmv1, &config.pids, 2.0, 1.0, 0.5)
                .is_ok()
        );

        let pid = pid_controller.valves[&PidValve::Cmv1].as_ref().unwrap();

        assert_eq!(pid.kp, 2.0);
        assert_eq!(pid.ki, 1.0);
        assert_eq!(pid.kd, 0.5);
        assert_eq!(pid.p_limit, 50.0);
        assert_eq!(pid.i_limit, 60.0);
        assert_eq!(pid.d_limit, 70.0);
    }

    #[test]
    fn test_update_setpoint() {
        let mut pid_controller = PidController::new();
        let config = Config::new();

        // No PID controller yet.
        assert!(
            pid_controller
                .update_setpoint(PidValve::Cmv1, 20.0)
                .is_err()
        );

        // Set up the PID controller for CMV1.
        let _ = pid_controller.set_setpoint(
            &config.pids,
            config.pid_output_limit,
            PidValve::Cmv1,
            15.0,
        );
        assert!(pid_controller.update_setpoint(PidValve::Cmv1, 20.0).is_ok());

        let pid = pid_controller.valves[&PidValve::Cmv1].as_ref().unwrap();
        assert_eq!(pid.setpoint, 20.0);
    }

    #[test]
    fn test_step_value() {
        let mut pid_controller = PidController::new();
        let mut config = Config::new();
        config.pid_output_limit = 3.0;

        // CMV1 has the PID controller set up.
        let setpoint = 15.0;
        pid_controller
            .set_setpoint(
                &config.pids,
                config.pid_output_limit,
                PidValve::Cmv1,
                setpoint,
            )
            .unwrap();

        let mut measurement = 30.0;
        let mut output = pid_controller
            .step_value(PidValve::Cmv1, measurement)
            .unwrap();

        assert_eq!(output.p, -15.0);
        assert_eq!(output.i, 0.0);
        assert_eq!(output.d, 0.0);
        assert_eq!(output.output, -3.0);

        // Step the CMV1 with a simple plant until the setpoint is reached.
        let plant_gain = 0.5;
        let max_steps = 100;

        measurement = valve_plant_update(plant_gain, measurement, output.output);

        let mut steps = 1;
        while (setpoint - measurement).abs() > EPSILON {
            assert!(steps < max_steps, "Setpoint is not reached.");

            output = pid_controller
                .step_value(PidValve::Cmv1, measurement)
                .unwrap();
            measurement = valve_plant_update(plant_gain, measurement, output.output);

            steps += 1;
        }

        assert_relative_eq!(measurement, setpoint, epsilon = EPSILON);

        // CMV2 does not have the PID controller set up.
        assert!(pid_controller.step_value(PidValve::Cmv2, 10.0).is_none());
    }
}
