# Version History

## 0.1.10

- Added the dependency of `pid`.
- Added the `PidValve` to `enums.rs`.
- Added the **NUM_PIER_FAN**, **COEFFICIENTS_DYNALENE**, **COEFFICIENTS_GLYCOL** to `constants.rs`.
- Added the thermal power dissipation and PID parameters to the `parameters_app.yaml`.
- Updated the `config.rs`.
- Added the `thermal_power_dissipation_calculator.rs`, `control_loop.rs`, and `pid_controller.rs`.
- Added the `MockPierFan.set_speed()`
- Updated the `MockPlant.write_analog_output()`.
- Fixed the `clippy` warning in `data_acquisition.rs` from the latest `rust` and `clippy` version 1.100.1.
- Added the `DataAcquisition.thermal_power_dissipation_calculator`, `DataAcquisition.set_pier_fan_speed()`, and `DataAcquisition.process_telemetry()`.
- Added the **ParametersSetPierFanSpeed** in `command_format.rs`.
- Added the **CommandSetPierFanSpeed** in `command_data_acquisition.rs`.
- Updated the `data_acquisition_process.rs` and `telemetry_data_acquisition.rs`.
- Fixed the test in `model.rs` to be compatible with the Windows platform.
- Updated the documents.

## 0.1.9

- Modified the way to use the log level, such as using the `log::info!()` instead of `info!()`.

## 0.1.8

- Adapted the `ts_control_utils` v0.2.0.
- Removed the redundent error messages in `main.rs`.

## 0.1.7

- Removed the underscore of fields.
- Changed the package name and added the **features** to `Cargo.toml`.
- Added the dependencies of `flexi_logger`, `libc`, `signal-hook`, and `clap`.
- Updated the `parameters_app.yaml`, `README.md`, and `class_diagram.md`.
- Added the `logspecification.toml`, `dynalene` script, `deployment.md`, and `communication_diagram.md`.
- Reported the instrument status after starting the instrument in `MockPlant.update_digital_inputs()`.
- Fixed the `TelemetryServer.process_telemetry()` to detect the close of connection from peer.
- Added the classes of **Status**, **Controller**, **CommandSwitchCommandSource**, and **Model**.
- Added the `application.rs`.
- Updated the `event.rs` and `command_format.rs`, and `main.rs`.

## 0.1.6

- Added the **CommandStatus** and **Commander** to `enums.rs`.
- Updated the `constants.rs`.
- Updated the `parameters_app.yaml`.
- Updated the `utility.rs`.
- Updated the **Config**.
- Updated the **DataAcquisition**.
- Added the **CommandFormat**, **CommandSchema**, **CommandDataAcquisition**, **DataAcquisitionProcess**, and **Event**.
- Copied and modify the **TelemetryServer**, **CommandServer**, and **CommandTelemetryServer** from the **ts_mtm2_controller**.
- Added the `communication_protocol.md`.
- Updated the `class_diagram.md` and `README.md`.

## 0.1.5

- Added the dependencies of `serde`, `serde_json`, and `log`.
- Derived the **Clone** to DAQ classes.
- Supported the **Default** in `recirculation_pump.rs`.
- Updated the `constants.rs.`
- Updated the `parameters_app.yaml`.
- Added the **EventQueue**, **TelemetryDefault**, **TelemetryDataAcquisition**, and **Telemetry** classes.
- Updated the **DataAcquisition** class.
- Updated the class diagram.

## 0.1.4

- Added the dependency of `strum` and `regex`.
- Added the **BYTES_HOLDING_REGISTER** and **MAX_ANALOG_INPUT_OUTPUT** to `constants.rs.`.
- Added the chiller and tank level sensor settings to `parameters_app.yaml` and update the **Config**.
- Added the **Chiller**, **MockChiller**, **ModbusCommunicator**, **TankLevel**, and **DataAcquisition** classes.
- Added the **PLANT_TANK_LEVEL_VOLTAGE** and **PLANT_NUM_CHANNEL_ANALOG_INPUT_OUTPUT** to `mock_constants.rs`.
- Added the digital/analog input/output enums to `enums.rs`.
- Updated the **MockPlant** class and **PierFan** class.
- Updated the class diagram.
- Updated the **README.md**.

## 0.1.3

- Used the `rubincr.lsst.org` for docker image in `Jenkinsfile`.

## 0.1.2

- Added the dependency of `strum_macros`.
- Added the **addresses_recirculation_pump** to `parameters_app.yaml` and update the **Config**.
- Added the **RecirculationPump** class and **MockRecirculationPump** class.
- Updated the **MockPlant** class.
- Updated the class diagram.
- Updated the **README.md**.

## 0.1.1

- Added the dependencies of `crc`, `approx`, and `ts_control_utils`.
- Added the daq classes: **Flowmeter**, **PowerGridMonitor**, and **PierFan**.
- Added the mock classes: **MockFlowmeterGroup**, **MockPressureTransducerGroup**, **MockPowerGridMonitor**, and **MockPierFan**.
- Added the `utility.rs` and `enums.rs`.
- Updated the `constants.rs` and `mock_constants.rs`.
- Removed the **Default** in **MockPressureTransducer**.
- Used the `f32` instead of `f64` in **MockPressureTransducer** and **MockTemperatureHub**.
- Added the `parameters_app.yaml`.
- Added the **Config**.
- Updated the **MockPlant**.
- Updated the class diagram.
- Updated the **README.md**.

## 0.1.0

- Initial version to setup the repository.
- Added the prototype of plant model.
