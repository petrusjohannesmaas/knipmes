Feature: Processes
  See every user's processes, search them, and act on your own.

  Scenario: Kill one of my processes
    Given I started "sleep 600" and remembered its PID
    When I open Processes and search for "sleep 600"
    And I press Kill on the remembered process and confirm
    Then the remembered process leaves the list within 6 seconds
    And the remembered process has exited
