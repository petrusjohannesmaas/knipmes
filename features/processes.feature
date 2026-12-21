Feature: Processes
  See every user's processes, search them, and act on your own.

  Scenario: Kill one of my processes
    Given I started "sleep 600" and remembered its PID
    When I open Processes and search for "sleep 600"
    And I press Kill on the remembered process and confirm
    Then the remembered process leaves the list within 6 seconds
    And the remembered process has exited

  Scenario: Sorting by CPU, memory and PID
    Given the backend reports three processes
    When I click "Processes"
    Then the processes are listed as "bravo, charlie, alpha"
    When I sort the processes by "Memory"
    Then the processes are listed as "alpha, charlie, bravo"
    When I sort the processes by "PID"
    Then the processes are listed as "charlie, bravo, alpha"
    When I sort the processes by "CPU"
    Then the processes are listed as "bravo, charlie, alpha"

  Scenario: Inspect opens a side sheet
    Given the backend reports three processes
    When I click "Processes"
    And I press Inspect on "bravo"
    Then a side sheet for "bravo" covers the right edge of the window
    When I close the side sheet
    Then the side sheet is gone
