Feature: Toolchains
  See the installed and latest versions of Node, Rust, Python and Go.

  Scenario: Toolchains shows installed versions
    Given the app is open
    When I open Toolchains
    Then Node, Rust, Python and Go each show an installed version number

  Scenario: An outdated toolchain says how far behind it is
    Given the backend reports an outdated Node and a current Go
    When I click "Toolchains"
    Then Node says "2 major versions behind"
    And Go says nothing about being behind
