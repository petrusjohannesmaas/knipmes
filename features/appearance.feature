Feature: Appearance
  The Appearance page chooses the colour mode, lists the built-in themes and
  reads a theme file. An uploaded theme applies at once and can be removed.

  Scenario: The built-in themes are listed
    Given the app is open
    When I click "Appearance"
    Then the page heading is "Appearance"
    And the theme "Knipmes" is listed
    And the theme "Nord" is listed
    And the agent prompt button is on the Appearance page

  Scenario: An uploaded theme applies and is removed
    Given the app is open
    When I click "Appearance"
    And I upload a theme file
    Then the theme "E2E Theme" is listed
    And the theme "E2E Theme" is active
    And the page background is "#123456"
    When I remove the theme "E2E Theme"
    Then the theme "Knipmes" is active
