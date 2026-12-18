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

use crate::config::Config;
use crate::constants::{
    NUM_PIER_FAN, NUM_TEMPERATURE_HUB, NUMS_FLOWMETER, NUMS_PRESSURE_TRANSDUCER,
};

pub struct InternalTimer {
    // Number of consecutive failed readings of each item.
    counts: Vec<i32>,
    // Maximum number of consecutive failed readings that the cached value can
    // still be used.
    stale_limit: i32,
}

impl InternalTimer {
    /// Create a new internal stale timer.
    ///
    /// # Arguments
    /// * `num` - Number of the items to track.
    /// * `stale_limit` - Maximum number of consecutive failed readings that
    ///   the cached value can still be used.
    ///
    /// # Returns
    /// A new instance of `InternalTimer`.
    pub fn new(num: usize, stale_limit: i32) -> Self {
        Self {
            counts: vec![0; num],
            stale_limit,
        }
    }

    /// Get the count of consecutive failed readings of the item.
    ///
    /// # Arguments
    /// * `idx` - Index of the item.
    pub fn count(&self, idx: usize) -> i32 {
        self.counts[idx]
    }

    /// Reset the timer of the item. Call this after a successful reading.
    ///
    /// # Arguments
    /// * `idx` - Index of the item.
    pub fn reset(&mut self, idx: usize) {
        self.counts[idx] = 0;
    }

    /// Record a failed reading of the item and check if the cached value is
    /// still usable.
    ///
    /// # Arguments
    /// * `idx` - Index of the item.
    ///
    /// # Returns
    /// True if the cached value can be used. Otherwise, false and the default
    /// value should be used instead.
    pub fn fail(&mut self, idx: usize) -> bool {
        if self.counts[idx] < self.stale_limit {
            self.counts[idx] += 1;
            return true;
        }

        false
    }
}

pub struct StaleTimer {
    // Temperature hubs
    pub temperature_hubs: InternalTimer,
    // Pressure transducers
    pub pressures: InternalTimer,
    // Power grid monitors
    pub power_grid_monitors: InternalTimer,
    // Flowmeters
    pub flowmeters: InternalTimer,
    // Pier fans
    pub pier_fans: InternalTimer,
    // Recirculation pumps
    pub recirculation_pumps: InternalTimer,
    // Chillers
    pub chillers: InternalTimer,
}

impl StaleTimer {
    /// Create new stale timer.
    ///
    /// # Notes
    /// Stale timers of the telemetry readings. If a reading fails, the cached
    /// value is used until the number of consecutive failures exceeds the
    /// `Config.stale_limit`. After that, the default value (such as 0.0) is
    /// used instead.
    ///
    /// # Arguments
    /// * `config` - The configuration.
    ///
    /// # Returns
    /// A new instance of `StaleTimer`.
    pub fn new(config: &Config) -> Self {
        let stale_limit = config.stale_limit;
        let num_addresses = |key: &str| config.addresses.get(key).map_or(0, |v| v.len());

        Self {
            temperature_hubs: InternalTimer::new(NUM_TEMPERATURE_HUB, stale_limit),
            pressures: InternalTimer::new(NUMS_PRESSURE_TRANSDUCER.iter().sum(), stale_limit),
            power_grid_monitors: InternalTimer::new(
                num_addresses("power_grid_monitor"),
                stale_limit,
            ),
            flowmeters: InternalTimer::new(NUMS_FLOWMETER.iter().sum(), stale_limit),
            pier_fans: InternalTimer::new(NUM_PIER_FAN, stale_limit),
            recirculation_pumps: InternalTimer::new(
                num_addresses("recirculation_pump"),
                stale_limit,
            ),
            chillers: InternalTimer::new(num_addresses("chiller"), stale_limit),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_reset() {
        let mut internal_timer = InternalTimer::new(3, 2);
        internal_timer.counts[0] = 1;
        internal_timer.counts[2] = 1;

        assert_eq!(internal_timer.count(0), 1);
        assert_eq!(internal_timer.count(2), 1);

        internal_timer.reset(0);
        internal_timer.reset(2);

        assert_eq!(internal_timer.count(0), 0);
        assert_eq!(internal_timer.count(2), 0);
    }

    #[test]
    fn test_fail() {
        let mut internal_timer = InternalTimer::new(2, 2);

        assert!(internal_timer.fail(0));
        assert!(internal_timer.fail(0));
        assert!(!internal_timer.fail(0));
        assert!(!internal_timer.fail(0));

        assert_eq!(internal_timer.count(0), 2);
    }
}
