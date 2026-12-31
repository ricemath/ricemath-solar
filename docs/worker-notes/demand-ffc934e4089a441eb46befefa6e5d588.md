I will inspect the failing root export index test and the merged number types change.
The reported failure is likely because public type exports are checked against the README function index.
I will trace the intended README conventions, then make the smallest allowed documentation or test adjustment.
I will run the affected test and applicable lint checks; the whole gate is prohibited for this run.
The index test also asserts that every re-export is a function; number:: exports are public types, so I excluded that module in the existing type-module skip list.
Next I will run the failing doc index test and number type test, then fmt/clippy and lint checker.
