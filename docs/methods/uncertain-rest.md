# Remaining forms with uncertainty

The nominal value is calculated by the plain function in the caller's type. For independent perturbations dx, the linearization is df = sum(g_i dx_i). Independence makes the cross terms of its variance zero, so Var(f) = sum(g_i^2 s_i^2). Standard deviations are accumulated with hypot to avoid overflow in squaring. This derives propagation, not the underlying empirical models.

Precision: slopes are computed in f64 using checked central differences and two widths. Uncertain inputs at detected steps, corners or infinite slopes return an error. Exact inputs are not varied. The standard deviation is rounded once to the caller's type. No correlations are inferred or accepted.

The quadratic one-sided differences and Richardson extrapolation follow from Taylor expansion: the leading error in (4 f(x+h/2) - 3 f(x) - f(x+h))/h is quadratic in h. Subtracting two widths cancels that error. One-sided slopes, central slopes and widths must agree within the documented checks in src/numeric_slope.rs. Domain endpoints use the available side.

## disc_kn_u

The nominal result comes from `disc_kn`. Apply the independent-input variance above to every continuous output. Input units and domains are those of the plain call.

## disc_u

The nominal result comes from `disc`. Apply the independent-input variance above to every continuous output. Input units and domains are those of the plain call.

## current_at_voltage_u

The nominal result comes from `current_at_voltage`. Apply the independent-input variance above to every continuous output. Input units and domains are those of the plain call.

## voltage_at_current_u

The nominal result comes from `voltage_at_current`. Apply the independent-input variance above to every continuous output. Input units and domains are those of the plain call.

## open_circuit_voltage_u

The nominal result comes from `open_circuit_voltage`. Apply the independent-input variance above to every continuous output. Input units and domains are those of the plain call.

## short_circuit_current_u

The nominal result comes from `short_circuit_current`. Apply the independent-input variance above to every continuous output. Input units and domains are those of the plain call.

## julian_day_u

The nominal result comes from `julian_day`. The fractional day has derivative one with exact year and month; the calendar-reform seam is unavailable for a nonzero standard deviation.

## sapm_iam_u

The nominal result comes from `sapm_iam`. Apply the independent-input variance above to every continuous output. Input units and domains are those of the plain call.

## desoto_parameters_u

The nominal result comes from `desoto_parameters`. Apply the independent-input variance above to every continuous output. Input units and domains are those of the plain call.

## max_power_point_u

The nominal result comes from `max_power_point`. Apply the independent-input variance above to every continuous output. Input units and domains are those of the plain call.

## panel_energy_day_u

The nominal result comes from `panel_energy_day`. Apply the independent-input variance above to every continuous output. Input units and domains are those of the plain call.

`table_iam`: uncertain: list input, use Monte Carlo of the caller.

For daily energy, the same perturbed input is used for every integration step; repeated steps are not treated as independent measurements. Output order is beam, sky diffuse, ground reflected, plane energy, horizontal energy, peak irradiance, output kWh. Peak hour and sun hours are discrete step selections, with no continuous first-order standard deviation.
