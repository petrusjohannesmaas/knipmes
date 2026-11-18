Feature: Timers & Cron
  See every system and user systemd timer and every cron entry, read only.

  Scenario: Timers lists the system timers
    Given the app is open on this machine
    When I open Timers & Cron
    Then apt-daily.timer is listed with the schedule "OnCalendar=*-*-* 06,18:00:00" and a next run
