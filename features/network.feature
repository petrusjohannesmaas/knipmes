Feature: Network Info
  See the local network this machine is on, and whether Tailscale is up.

  Scenario: Network Info shows the local network
    Given the app is open
    When I open Network Info
    Then an IPv4 address, a gateway and at least one DNS server show
    And Tailscale shows one of Connected, Disconnected or Not installed
