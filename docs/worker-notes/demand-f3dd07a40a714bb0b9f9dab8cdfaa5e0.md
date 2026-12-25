Row 2b: Ada Measured forms for sunset_hour_angle, tracker_ideal_rotation, tracker_rotation, tracker_surface, unix_to_julian_day.
Pattern found in ada/src: Measured overloads use Dual forward-mode AD in Ada (Position/Geometry Generic_Models), not C calls; I follow that existing pattern.
Plan: add Sqrt to Dual; Measured overloads in Position (sunset), Geometry (3 trackers), Time (unix); then run the coverage tool and gate.
