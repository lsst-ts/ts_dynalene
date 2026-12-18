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

use std::collections::HashMap;
use std::path::Path;

use ts_control_utils::utility::{get_index_from_array, get_parameter, get_parameter_array};

use crate::enums::PidValve;

#[derive(Debug, Default)]
pub struct Config {
    // The frequency of data acquisition (DAQ) loop in Hz.
    pub frequency_loop: f64,
    // Addresses for various devices on different buses.
    pub addresses: HashMap<String, Vec<u8>>,
    // IPs for the chillers.
    pub ips_chiller: Vec<String>,
    // Ports for the chillers.
    pub ports_chiller: Vec<i32>,
    // Tank levels.
    pub tank_levels: HashMap<String, Vec<f64>>,
    // Thermal power dissipation addresses and indices.
    pub thermal_power_dissipation: HashMap<String, Vec<usize>>,
    // PID controller output limit.
    pub pid_limit_output: f64,
    // PID controller parameters in the order of [Kp, Ki, Kd].
    pub pids: HashMap<String, Vec<f64>>,
    // Stale limit of the data reading.
    pub stale_limit: i32,
}

impl Config {
    /// Create a new config object.
    ///
    /// # Returns
    /// A new config object.
    ///
    /// # Panics
    /// This function will panic if any of the required parameters cannot be
    /// found in the configuration file.
    pub fn new() -> Self {
        let filepath = Path::new("config/parameters_app.yaml");

        let addresses = Self::read_addresses(filepath);
        let addresses_flowmeter: Vec<u8> =
            ["flowmeter_bus_0", "flowmeter_bus_1", "flowmeter_bus_2"]
                .iter()
                .flat_map(|bus| addresses[*bus].iter())
                .cloned()
                .collect();

        // Note we use the unwrap() here in the initialization to panic the
        // application immediately if any of the indices cannot be found.
        let thermal_addresses_flowmeter =
            get_parameter_array(filepath, "thermal_power_dissipation_addresses_flowmeter");

        let thermal_indices_flowmeter = thermal_addresses_flowmeter
            .iter()
            .map(|address| get_index_from_array(&addresses_flowmeter, &(*address as u8)).unwrap())
            .collect();

        Self {
            frequency_loop: get_parameter(filepath, "frequency_loop"),

            addresses,

            ips_chiller: get_parameter_array(filepath, "ips_chiller"),
            ports_chiller: get_parameter_array(filepath, "ports_chiller"),

            tank_levels: Self::read_tank_levels(filepath),

            thermal_power_dissipation: HashMap::from([
                (
                    String::from("addresses_flowmeter"),
                    thermal_addresses_flowmeter,
                ),
                (String::from("indices_flowmeter"), thermal_indices_flowmeter),
                (
                    String::from("indices_from_process_temperature"),
                    get_parameter_array(
                        filepath,
                        "thermal_power_dissipation_indices_from_process_temperature",
                    ),
                ),
                (
                    String::from("indices_to_process_temperature"),
                    get_parameter_array(
                        filepath,
                        "thermal_power_dissipation_indices_to_process_temperature",
                    ),
                ),
            ]),

            pid_limit_output: get_parameter(filepath, "pid_output_limit"),
            pids: Self::read_pids(filepath),

            stale_limit: get_parameter(filepath, "stale_limit"),
        }
    }

    /// Read addresses from the configuration file.
    ///
    /// # Arguments
    /// * `filepath` - Path to the configuration file.
    ///
    /// # Returns
    /// A HashMap containing addresses for various devices.
    fn read_addresses(filepath: &Path) -> HashMap<String, Vec<u8>> {
        HashMap::from([
            (
                String::from("pressure_transducer_bus_0"),
                get_parameter_array(filepath, "addresses_pressure_transducer_bus_0"),
            ),
            (
                String::from("pressure_transducer_bus_1"),
                get_parameter_array(filepath, "addresses_pressure_transducer_bus_1"),
            ),
            (
                String::from("pressure_transducer_bus_2"),
                get_parameter_array(filepath, "addresses_pressure_transducer_bus_2"),
            ),
            (
                String::from("flowmeter_bus_0"),
                get_parameter_array(filepath, "addresses_flowmeter_bus_0"),
            ),
            (
                String::from("flowmeter_bus_1"),
                get_parameter_array(filepath, "addresses_flowmeter_bus_1"),
            ),
            (
                String::from("flowmeter_bus_2"),
                get_parameter_array(filepath, "addresses_flowmeter_bus_2"),
            ),
            (
                String::from("power_grid_monitor"),
                get_parameter_array(filepath, "addresses_power_grid_monitor"),
            ),
            (
                String::from("pier_fan"),
                get_parameter_array(filepath, "addresses_pier_fan"),
            ),
            (
                String::from("recirculation_pump"),
                get_parameter_array(filepath, "addresses_recirculation_pump"),
            ),
            (
                String::from("chiller"),
                get_parameter_array(filepath, "addresses_chiller"),
            ),
        ])
    }

    /// Read the tank levels from the configuration file.
    ///
    /// # Arguments
    /// * `filepath` - Path to the configuration file.
    ///
    /// # Returns
    /// A HashMap containing tank level parameters.
    fn read_tank_levels(filepath: &Path) -> HashMap<String, Vec<f64>> {
        HashMap::from([
            (
                String::from("sensor_max_range"),
                get_parameter_array(filepath, "tank_level_sensor_max_range"),
            ),
            (
                String::from("distance_full"),
                get_parameter_array(filepath, "tank_level_distance_full"),
            ),
            (
                String::from("distance_empty"),
                get_parameter_array(filepath, "tank_level_distance_empty"),
            ),
        ])
    }

    /// Read the PID controller parameters from the configuration file.
    ///
    /// # Arguments
    /// * `filepath` - Path to the configuration file.
    ///
    /// # Returns
    /// A HashMap containing PID parameters in the order of [Kp, Ki, Kd]. The
    /// "limits" key holds the limits shared by all loops. The other keys are
    /// the control loops of the control mixing valves (CMV) and pressure
    /// control valves (PCV).
    fn read_pids(filepath: &Path) -> HashMap<String, Vec<f64>> {
        HashMap::from([
            (
                String::from("limits"),
                get_parameter_array(filepath, "pid_gain_limits"),
            ),
            (
                String::from(PidValve::Cmv1.as_ref()),
                get_parameter_array(filepath, "pid_cmv1"),
            ),
            (
                String::from(PidValve::Cmv2.as_ref()),
                get_parameter_array(filepath, "pid_cmv2"),
            ),
            (
                String::from(PidValve::Pcv1.as_ref()),
                get_parameter_array(filepath, "pid_pcv1"),
            ),
            (
                String::from(PidValve::Pcv2.as_ref()),
                get_parameter_array(filepath, "pid_pcv2"),
            ),
            (
                String::from(PidValve::Cmv20.as_ref()),
                get_parameter_array(filepath, "pid_cmv20"),
            ),
        ])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new() {
        let config = Config::new();

        assert_eq!(config.frequency_loop, 20.0);
        assert_eq!(config.addresses.len(), 10);
        assert_eq!(config.ips_chiller.len(), 2);
        assert_eq!(config.ports_chiller.len(), 2);
        assert_eq!(config.tank_levels.len(), 3);

        assert_eq!(config.thermal_power_dissipation.len(), 4);
        assert_eq!(
            config.thermal_power_dissipation["indices_flowmeter"],
            [1, 5, 3, 7, 11]
        );

        assert_eq!(config.pids.len(), 6);
        assert_eq!(config.pids["limits"], vec![100.0, 100.0, 100.0]);
        assert_eq!(config.pids["cmv1"], vec![1.0, 0.0, 0.0]);

        assert_eq!(config.stale_limit, 20);
    }
}
