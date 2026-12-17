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

struct LinearFitter {
    // The x and y coordinates of the first point used to define the linear
    // function.
    origins: [f64; 2],
    // The slope of the linear function.
    slope: f64,
}

struct Calculator {
    // The linear fitter for specific heat capacity.
    specific_heat_capacity: LinearFitter,
    // The linear fitter for density.
    density: LinearFitter,
}

pub struct ThermalPowerDissipationCalculator {
    // Calculator of the Dynalene HC20.
    dynalene: Calculator,
    // Calculator of the glycol 30%.
    glycol: Calculator,
}

impl LinearFitter {
    /// Creates a new `LinearFitter` with the specified origin and slope.
    ///
    /// # Arguments
    /// * `x1` - The first x-coordinate.
    /// * `x2` - The second x-coordinate.
    /// * `y1` - The y-coordinate corresponding to `x1`.
    /// * `y2` - The y-coordinate corresponding to `x2`.
    ///
    /// # Returns
    /// A new instance of `LinearFitter`.
    fn new(x1: f64, x2: f64, y1: f64, y2: f64) -> Self {
        let slope = (y2 - y1) / (x2 - x1);
        Self {
            origins: [x1, y1],
            slope,
        }
    }

    /// Fits the linear function to the given x value and returns the
    /// corresponding y value.
    ///
    /// # Arguments
    /// * `x` - The input value for which to compute the fitted y value.
    ///
    /// # Returns
    /// The fitted y value corresponding to the input x value.
    fn fit(&self, x: f64) -> f64 {
        self.origins[1] + self.slope * (x - self.origins[0])
    }
}

impl Calculator {
    /// Creates a new `Calculator` with the specified linear fitters.
    ///
    /// # Arguments
    /// * `temperatures` - An array containing the two temperature values.
    ///   The unit is degrees Celsius.
    /// * `specific_heat_capacities` - An array containing the two specific
    ///   heat capacity values. The unit is kJ/kg*K.
    /// * `densities` - An array containing the two density values. The unit is
    ///   kg/m^3.
    ///
    /// # Returns
    /// A new instance of `Calculator`.
    fn new(temperatures: &[f64], specific_heat_capacities: &[f64], densities: &[f64]) -> Self {
        Self {
            specific_heat_capacity: LinearFitter::new(
                temperatures[0],
                temperatures[1],
                specific_heat_capacities[0],
                specific_heat_capacities[1],
            ),
            density: LinearFitter::new(
                temperatures[0],
                temperatures[1],
                densities[0],
                densities[1],
            ),
        }
    }

    /// Calculate the thermal power dissipation based on the given process
    /// flow rate and temperatures.
    ///
    /// # Notes
    /// See the svi_ThermalPwrDiss_DynCalcs.vi and
    /// svi_ThermalPwrDiss_GlyCalcs.vi in the dynalene_system LabVIEW project.
    ///
    /// # Arguments
    /// * `to_process_flow_rate` - The flow rate of the process fluid in
    ///   liter/minute.
    /// * `from_process_temperature` - The initial process temperature in
    ///   degrees Celsius.
    /// * `to_process_temperature` - The final process temperature in degrees
    ///   Celsius.
    ///
    /// # Returns
    /// The calculated thermal power dissipation in kilowatts (kW).
    fn calculate(
        &self,
        to_process_flow_rate: f64,
        from_process_temperature: f64,
        to_process_temperature: f64,
    ) -> f64 {
        // Change the flow rate from liter/minute to m^3/hour
        let flow_rate = to_process_flow_rate * 0.06;

        let delta_temperature = from_process_temperature - to_process_temperature;

        // Change the unit to kilowatts (kW).
        // Note there is a round() for the density value that I do not
        // understand the reason in the original LabVIEW implementation.
        flow_rate
            * self.specific_heat_capacity.fit(to_process_temperature)
            * self.density.fit(to_process_temperature).round()
            * delta_temperature
            / 1000.0
    }
}

impl ThermalPowerDissipationCalculator {
    /// Creates a new instance of `ThermalPowerDissipationCalculator` with the
    /// given coefficients for Dynalene and Glycol.
    ///
    /// # Arguments
    /// * `coefficients_dynalene` - An array containing the six coefficients
    ///   for Dynalene.
    /// * `coefficients_glycol` - An array containing the six coefficients for
    ///   Glycol.
    ///
    /// # Returns
    /// A new instance of `ThermalPowerDissipationCalculator`.
    pub fn new(coefficients_dynalene: &[f64], coefficients_glycol: &[f64]) -> Self {
        Self {
            dynalene: Calculator::new(
                &coefficients_dynalene[0..2],
                &coefficients_dynalene[2..4],
                &coefficients_dynalene[4..6],
            ),
            glycol: Calculator::new(
                &coefficients_glycol[0..2],
                &coefficients_glycol[2..4],
                &coefficients_glycol[4..6],
            ),
        }
    }

    /// Calculates the thermal power dissipation for the given flow rates,
    /// temperatures, and statuses.
    ///
    /// # Notes
    /// See the svi_ThermalPowerDiss_Calcs.vi in dynalene_system LabVIEW
    /// project.
    ///
    /// # Arguments
    /// * `to_process_flow_rates` - An array of flow rates for each process:
    ///   [FS03, FS04, FS20, FS21, FS25]. The unit is liter/minute.
    /// * `from_process_temperatures` - An array of from-process temperatures
    ///   for each process: [TS02, TS04, TS21, TS23, TS25, TS27]. The unit is
    ///   degree Celsius.
    /// * `to_process_temperatures` - An array of to-process temperatures for
    ///   each process: [TS01, TS03, TS20, TS22, TS24, TS26]. The unit is
    ///   degree Celsius.
    /// * `statuses` - An array of boolean statuses indicating whether each
    ///   process is active. The order is: [TMA, test area, chiller 1,
    ///   chiller 2, and exhaust air]. The status is based on the sensor
    ///   statuses that are required to calculate the thermal power dissipation
    ///   for each process.
    ///
    /// # Returns
    /// An array containing the thermal power dissipation in kilowatts (kW) for
    /// each process. The order is the same as the `statuses`.
    pub fn calculate(
        &self,
        to_process_flow_rates: &[f64],
        from_process_temperatures: &[f64],
        to_process_temperatures: &[f64],
        statuses: &[bool],
    ) -> [f64; 5] {
        // TMA thermal power dissipation (Dynalene): -FS03 -TS02 -TS01
        let dissipation_tma = if statuses[0] {
            self.dynalene.calculate(
                to_process_flow_rates[0],
                from_process_temperatures[0],
                to_process_temperatures[0],
            )
        } else {
            0.0
        };

        // Test area thermal power dissipation (Dynalene): -FS04 -TS04 -TS03
        let dissipation_test_area = if statuses[1] {
            self.dynalene.calculate(
                to_process_flow_rates[1],
                from_process_temperatures[1],
                to_process_temperatures[1],
            )
        } else {
            0.0
        };

        // Chiller 1 thermal power dissipation (cold Glycol): -FS20 -TS21 -TS20
        let dissipation_chiller_1 = if statuses[2] {
            self.glycol.calculate(
                to_process_flow_rates[2],
                from_process_temperatures[2],
                to_process_temperatures[2],
            )
        } else {
            0.0
        };

        // Chiller 2 thermal power dissipation (cold Glycol): -FS21 -TS23 -TS22
        let dissipation_chiller_2 = if statuses[3] {
            self.glycol.calculate(
                to_process_flow_rates[3],
                from_process_temperatures[3],
                to_process_temperatures[3],
            )
        } else {
            0.0
        };

        // Exhaust air thermal power dissipation (cold Glycol):
        // -FS25 -TS25 & TS27 (average) -TS24 & TS26 (average)
        let dissipation_exhaust_air = if statuses[4] {
            self.glycol.calculate(
                to_process_flow_rates[4],
                (from_process_temperatures[4] + from_process_temperatures[5]) / 2.0,
                (to_process_temperatures[4] + to_process_temperatures[5]) / 2.0,
            )
        } else {
            0.0
        };

        [
            dissipation_tma,
            dissipation_test_area,
            dissipation_chiller_1,
            dissipation_chiller_2,
            dissipation_exhaust_air,
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use approx::assert_relative_eq;

    use ts_control_utils::utility::assert_relative_eq_vector;

    use crate::constants::{COEFFICIENTS_DYNALENE, COEFFICIENTS_GLYCOL};

    const EPSILON: f64 = 1e-2;

    #[test]
    fn test_linear_fitter() {
        let linear_fitter_positive = LinearFitter::new(1.0, 2.0, 3.0, 6.0);

        assert_eq!(linear_fitter_positive.fit(1.0), 3.0);
        assert_eq!(linear_fitter_positive.fit(2.0), 6.0);
        assert_eq!(linear_fitter_positive.fit(1.5), 4.5);

        let linear_fitter_negative = LinearFitter::new(1.0, 2.0, 6.0, 4.0);

        assert_eq!(linear_fitter_negative.fit(1.0), 6.0);
        assert_eq!(linear_fitter_negative.fit(2.0), 4.0);
        assert_eq!(linear_fitter_negative.fit(1.5), 5.0);
    }

    #[test]
    fn test_calculator() {
        // Dynalene HC20
        let dynalene = Calculator::new(
            &COEFFICIENTS_DYNALENE[0..2],
            &COEFFICIENTS_DYNALENE[2..4],
            &COEFFICIENTS_DYNALENE[4..6],
        );

        // Compare with the calculation in svi_ThermalPwrDiss_DynCalcs.vi
        assert_relative_eq!(
            dynalene.calculate(1234.0, 21.0, 37.0),
            -4734.03,
            epsilon = EPSILON
        );

        // Glycol 30%
        let glycol = Calculator::new(
            &COEFFICIENTS_GLYCOL[0..2],
            &COEFFICIENTS_GLYCOL[2..4],
            &COEFFICIENTS_GLYCOL[4..6],
        );

        // Compare with the calculation in svi_ThermalPwrDiss_GlyCalcs.vi
        assert_relative_eq!(
            glycol.calculate(1234.0, 21.0, 37.0),
            -4512.58,
            epsilon = EPSILON
        );
    }

    #[test]
    fn test_thermal_power_dissipation_calculator() {
        let thermal_power =
            ThermalPowerDissipationCalculator::new(&COEFFICIENTS_DYNALENE, &COEFFICIENTS_GLYCOL);

        let to_process_flow_rates = [1234.0; 5];
        let from_process_temperatures = [21.0, 22.0, 23.0, 24.0, 20.0, 22.0];
        let to_process_temperatures = [37.0, 38.0, 39.0, 40.0, 36.0, 38.0];

        // All processes are active.
        assert_relative_eq_vector(
            &thermal_power.calculate(
                &to_process_flow_rates,
                &from_process_temperatures,
                &to_process_temperatures,
                &[true; 5],
            ),
            &[-4734.03, -4733.62, -4515.31, -4518.86, -4512.58],
            EPSILON,
        );

        // Only some processes are active. The inactive ones should be 0.
        assert_relative_eq_vector(
            &thermal_power.calculate(
                &to_process_flow_rates,
                &from_process_temperatures,
                &to_process_temperatures,
                &[true, false, true, false, false],
            ),
            &[-4734.03, 0.0, -4515.31, 0.0, 0.0],
            EPSILON,
        );

        // No process is active.
        assert_relative_eq_vector(
            &thermal_power.calculate(
                &to_process_flow_rates,
                &from_process_temperatures,
                &to_process_temperatures,
                &[false; 5],
            ),
            &[0.0; 5],
            EPSILON,
        );
    }
}
