Feature: the Python bulk call with statistics

  Scenario: Python summary equals a second pass
    Given a column with failed rows
    When call_array and call_batch run with summary=True
    Then the summary is equal to a second pass over the stored results, and the failed rows are counted

  Scenario: Statistics only
    Given values=False in Python
    When the call runs
    Then no result array is made and the statistics are the same as those of the call that returns the values

  Scenario: Call without statistics is unchanged
    Given a call with no statistics parameter
    When it runs
    Then its return type and its result bits are the same as the reference results from before this change

  Scenario: Chunks keep whole-file row numbers
    Given the rows in chunks with their first row number
    When the statistics continue over the chunks
    Then the row of the largest value is the row in the whole file

  Scenario: Limits, histogram and groups in Python
    Given limits, histogram=(low, high, bins) and a group number for each row in groups
    When the call runs
    Then the rows below and above the limits, the bins and the summary of each group are equal to a second pass over the stored results

  Scenario: Four threads with merge
    Given the rows divided over four Python threads
    When the statistics objects are joined with merge
    Then the counts and the smallest and largest with their row are equal to one call, and the mean and standard deviation agree within the tolerance that the test states

  Scenario: Zero rows and all rows failed
    Given zero rows and a table where all rows fail
    When summary=True is used
    Then the call raises no error, the count of good rows is 0, and the failed count is 0 and the number of rows respectively

  Scenario: Guide example runs
    Given the statistics example in docs/guide/bulk-data.md
    When the documentation example check of the gate runs
    Then the example runs with no error and its output is the output that the guide shows
