Feature: Services
  See the system and user .service units, and act on one.

  Scenario: Services lists system units
    Given the app is open
    When I open Services
    Then "ssh.service" is listed with scope "System" and state "active"
