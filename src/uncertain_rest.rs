//! Remaining independent-input measured forms. Units and domains follow each plain call.
//! Fixed-seed and analytic tests check standard deviations and exact nominal result bits.
#[path = "generated/uncertain_rest.rs"]
mod forms;
pub use forms::{
    current_at_voltage_u, desoto_parameters_u, disc_kn_u, disc_u, julian_day_u, max_power_point_u,
    open_circuit_voltage_u, panel_energy_day_u, sapm_iam_u, short_circuit_current_u,
    voltage_at_current_u,
};
