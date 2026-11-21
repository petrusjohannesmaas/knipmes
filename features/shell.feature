Feature: App shell
  The app opens on Ping & Traceroute. The sidebar lists the tools with their
  icons, then Appearance below a divider.

  Scenario: The app opens on Ping & Traceroute
    Given the app has started
    When the window shows
    Then the sidebar lists exactly "Ping & Traceroute", "Processes", "Network Info", "Services", "Toolchains", "Timers & Cron", "Appearance" in that order
    And the sidebar has no headings
    And the page heading is "Ping & Traceroute"

  Scenario: The sidebar shows the machine and user
    Given the app is open
    Then the machine box shows this machine's hostname and user

  Scenario: Opening a tool from the sidebar
    Given the app is open
    When I click "Services"
    Then the page heading is "Services"
    And only the "Services" title has aria-current="page"
