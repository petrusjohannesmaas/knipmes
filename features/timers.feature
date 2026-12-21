Feature: Timers & Cron
  See every system and user systemd timer and every cron entry, read only.

  Scenario: Timers lists the system timers
    Given the app is open
    When I open Timers & Cron
    Then apt-daily.timer is listed with the schedule "OnCalendar=*-*-* 06,18:00:00" and a next run

  Scenario: Timers are ordered by next run, with relative times
    Given the backend reports timers out of order
    When I click "Timers & Cron"
    Then the timers are listed as "soon.timer, later.timer, never.timer"
    And "soon.timer" ran "11 min ago" and runs next "in 4 min"
    And "later.timer" runs next "in 3 days"
    And the line above the table names "soon.timer" as next to run
