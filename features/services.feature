Feature: Services
  See the system and user .service units, and act on one.

  Scenario: Services lists system units
    Given the app is open
    When I open Services
    Then "ssh.service" is listed with scope "System" and state "active"

  Scenario: Filtering by state, with failed units marked
    Given the backend reports running, stopped and failed units
    When I click "Services"
    Then the header counts "1 running" and "1 failed"
    And only the row for "backup.service" is tinted
    When I filter services by the state "Running"
    Then the services listed are "ssh.service"
    When I filter services by the state "Stopped"
    Then the services listed are "rsync.service"
    When I filter services by the state "Failed"
    Then the services listed are "backup.service"
