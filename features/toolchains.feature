Feature: Toolchains
  See the installed and latest versions of Node, Rust, Python and Go.

  Scenario: Toolchains shows installed versions
    Given the app is open on a machine with all four
    When I open Toolchains
    Then Node, Rust, Python and Go each show an installed version number
