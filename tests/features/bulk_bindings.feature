Feature: the bulk call in C and in Python

  Scenario: Every table function has the bits of the plain call in C and Python
    Given every function of the table
    When it runs in bulk through the C library, the ctypes form and the compiled form
    Then each row has the bits of the plain call

  Scenario: One bad row does not stop the call in C and Python
    Given a column with one bad row
    When the bulk call runs through the C library, the ctypes form and the compiled form
    Then that row has NaN and the status code of Rust, and the other rows have the plain bits

  Scenario: C finds the id from the name
    Given the name of each function of the table and one unknown name
    When the C function that finds the id runs
    Then it gives the id of the Rust table, and the documented error for the unknown name

  Scenario: Python without NumPy
    Given Python without NumPy
    When the package is imported and call_batch runs on array.array data
    Then it works, and call_array gives an ImportError that names the extra

  Scenario: call_array takes lists, NumPy arrays and pandas columns
    Given the same rows as lists, as NumPy arrays and as pandas columns
    When call_array runs
    Then each form gives equal bits and the library is called one time for the whole array

  Scenario: The interpreter lock is released
    Given a long bulk call on one Python thread
    When a second Python thread counts during that call
    Then the counter increases before the call ends, in the ctypes form and in the compiled form

  Scenario: Four Python threads give the result of one call
    Given the rows cut into four parts on four Python threads
    When the results are joined
    Then they are equal to one call, bit for bit

  Scenario: Edge cases
    Given zero rows, an unknown name, a buffer of the wrong item type and a read-only output buffer
    When the bulk call runs
    Then it writes nothing and raises the documented error
