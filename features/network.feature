Feature: Network Info
  See the local network this machine is on, and whether Tailscale is up.

  Scenario: Network Info shows the local network
    Given the app is open
    When I open Network Info
    Then an IPv4 address, a gateway and at least one DNS server show
    And Tailscale shows one of Connected, Disconnected or Not installed

  Scenario: The route from this machine to the public IP
    Given the backend reports a network behind a gateway
    When I click "Network Info"
    Then the route reads "192.0.2.116/24", "192.0.2.1 (eth0)" and "203.0.113.7" from left to right
