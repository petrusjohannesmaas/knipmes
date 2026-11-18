Feature: Ping and traceroute
  Type a host, press Ping or Traceroute, and watch the run arrive line by line.

  Scenario: Ping a reachable host
    Given the Ping & Traceroute page is open
    When I type "127.0.0.1" and press Ping
    Then at least one reply row appears
    And the page says "127.0.0.1 is reachable"

  Scenario: Trace the route to this machine
    Given the Ping & Traceroute page is open
    When I type "127.0.0.1" and press Traceroute
    Then hop 1 appears
