Feature: the Rust bulk call with statistics

  Scenario: Summary equals a second pass
    Given a column with failed rows
    When a Rust bulk call asks for the summary
    Then count, mean, standard deviation, smallest and largest with their row are equal to a second pass over the stored results, and the failed rows are counted and left out

  Scenario: Zero rows and all rows failed
    Given a table with zero rows and a table where all rows fail
    When the summary is asked for
    Then the count of good rows is 0, the failed count is 0 and the number of rows respectively, and no smallest or largest row is reported

  Scenario: Limits and histogram equal a second pass
    Given limits and a histogram with values on a limit and on a bin edge
    When the Rust bulk call runs
    Then the rows below and above the limits and the count of each bin are equal to a second pass over the stored results

  Scenario: Chunks keep whole-file row numbers
    Given the rows in chunks with their first row number
    When the statistics continue over the chunks
    Then the row of the largest value is the row in the whole file and the counts are equal to those of one call

  Scenario: Each group has its summary
    Given a group number for each row
    When the Rust bulk call runs
    Then each group has the summary of its rows

  Scenario: Four threads with merge
    Given the rows divided over four threads
    When their statistics are merged
    Then the counts and the smallest and largest with their row are equal to one call, and the mean and standard deviation agree within the tolerance that the test states

  Scenario: Statistics without a stored column
    Given a result column that is absent
    When only its statistics are asked for
    Then the statistics are equal to those of the call that stores the column, and the call makes no allocation

  Scenario: Call without statistics is unchanged
    Given a bulk call with no statistics
    When it runs
    Then its result bits are the same as those of the present call, and docs/benchmarks.md records a measured slowdown of not more than 3 percent
