package solar

import "errors"

// ErrInvalidInput identifies an input outside its domain.
var ErrInvalidInput = errors.New("invalid input")

// ErrNoValue identifies valid inputs for which no finite value exists.
var ErrNoValue = errors.New("no value")

// InvalidInputError names the invalid argument or field and explains why.
type InvalidInputError struct{ Name, Reason string }

func (e *InvalidInputError) Error() string { return "invalid input " + e.Name + ": " + e.Reason }

// Is reports whether target is ErrInvalidInput.
func (*InvalidInputError) Is(target error) bool { return target == ErrInvalidInput }

// NoValueError explains why valid inputs have no finite result.
type NoValueError struct{ Reason string }

func (e *NoValueError) Error() string { return "no value: " + e.Reason }

// Is reports whether target is ErrNoValue.
func (*NoValueError) Is(target error) bool { return target == ErrNoValue }
