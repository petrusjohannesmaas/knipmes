Feature: App shell
  The app opens on Ping & Traceroute. The sidebar is a flat list of tool
  titles with no headings.

  Scenario: The app opens on Ping & Traceroute
    Given the app has started
    When the window shows
    Then the sidebar lists exactly "Ping & Traceroute", "Processes", "Network Info", "Services", "Toolchains", "Timers & Cron" in that order
    And the sidebar has no headings
    And the page heading is "Ping & Traceroute"

  Scenario: Opening a tool from the sidebar
    Given the app is open
    When I click "Services"
    Then the page heading is "Services"
    And only the "Services" title has aria-current="page"
