<h1 align="center">SQL Sentry 19 - Database Monitoring Dashboard on Windows 10/11</h1>

<p align="center"><i>SQL Sentry 19 is a monitoring and performance dashboard for Microsoft SQL Server environments. It collects wait statistics, query plans and server health data into one view, alerting database administrators and operations teams before small slowdowns become outages.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-44cc11?style=flat" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2563eb?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-1f6feb?style=flat" alt="Version 2026.1"></p>

<p align="center"><img src="./assets/cover.png" alt="SQL Sentry 19 on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://jenkinshemant76.github.io/sql-sentry-19/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About SQL Sentry 19

SQL Sentry 19 is a Windows desktop application for monitoring SQL Server performance, published by SolarWinds. Unlike general-purpose server monitors that only report whether a machine is up, it reads the internals of the database engine itself, showing which queries are waiting, which plans are regressing, and which conditions deserve an alert.

The program was built for the everyday work of a database administrator: watching several servers at once, investigating why a report ran slowly this morning, and setting rules so that the pager goes off only when something genuinely matters. It runs alongside SQL Server Management Studio rather than replacing it, handling the monitoring and alerting layer while SSMS remains the place for writing queries and changing schema.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | 2 cores | 4 cores or more |
| RAM | 4 GB | 8 GB or more |
| Network | Connection to monitored SQL Server instances | Wired LAN with low latency to targets |
| Storage | 2 GB free space | SSD with 10 GB or more for the monitoring repository |
| SQL Server | SQL Server 2016 or later on monitored instances | SQL Server 2019 or 2022 with Query Store enabled |

## What It Does

* Collects wait statistics from monitored SQL Server instances and groups them by wait type over time.
* Captures query execution plans and highlights the operators responsible for the largest share of cost.
* Evaluates alerting rules against live performance counters and raises notifications when thresholds are crossed.
* Displays environment health views that summarize every registered instance, database and availability group on one dashboard.
* Correlates a slow query with the blocking chain, resource waits and plan changes active at the moment it ran.
* Records historical baselines so that today's performance can be compared against a normal week.
* Exports collected data and alert history to reports for review or handover.

## Why It's Useful

When a user reports that a report has been slow since this morning, the hard part is usually not fixing the query but finding out what changed. SQL Sentry 19 keeps the history that makes that possible: wait statistics, plan changes, and blocking events are recorded continuously, so the moment can be reconstructed hours or days later instead of guessed at.

Environments with more than a handful of servers are difficult to watch by hand. Checking each instance in Management Studio means opening connections one by one and remembering what looked normal last time. A dashboard that lists every instance with its current health and a single alert list turns that routine into a glance.

Alerting rules also remove a specific kind of risk. Without them, teams tend to either ignore warnings entirely or over-alert until people stop reading the messages. Rules tied to real thresholds, such as wait time per query or disk latency, let the pager stay quiet until something genuinely needs attention.

## Getting Started

1. Run the installer and complete setup, then launch SQL Sentry 19 and sign in to the monitoring service when prompted.
2. Open the Navigator pane and choose Add Instance to register your first SQL Server, entering the server name and a monitoring account with read access.
3. Go to Settings > Alerting and enable the default rule set so that basic conditions such as blocked sessions and low disk space produce notifications.
4. Leave the application running for a few hours so that baseline data accumulates, then open the Environment Health view to confirm the instance appears with live metrics.
5. Run a deliberately slow query against a test database and check that it appears in the Top SQL view, which confirms collection is working end to end.

## Common Tasks

**Investigate a slow query.** Open the Top SQL view, sort by total duration for the affected time range, and select the query. The details pane shows its plan, wait breakdown and any plan changes recorded during that window.

**Set up an alert for blocking.** Go to Settings > Alerting, create a new rule based on the blocking condition, set the threshold in seconds, and assign an email or notification target. The rule begins evaluating as soon as it is saved.

**Compare performance across a week.** Open the instance dashboard, switch the time range to the last seven days, and overlay the current day against the stored baseline. Spikes that repeat at the same hour usually point to scheduled jobs.

**Check an availability group.** Select the group in the Navigator and open its health view to see replica synchronization state, lag and recent failover events side by side.

## FAQ

### Does SQL Sentry 19 store its monitoring data on the monitored server?

No. Historical data is kept in a separate monitoring repository, so collection does not add load to the databases being watched and the history survives if a monitored instance is rebuilt.

### Can it monitor SQL Server instances running in Azure or on other clouds?

Yes, provided the instance is reachable over the network and the monitoring account has the required read permissions. Cloud-hosted and on-premises instances appear in the same dashboard.

### What happens to alerts while the console is closed?

Alert rules are evaluated by the monitoring service rather than the desktop window, so notifications continue to be raised and recorded even when the console is not open.

### Can several team members share one monitoring setup?

Yes. Multiple consoles can connect to the same monitoring service, so each administrator sees the same instances, history and alert configuration rather than maintaining a separate copy.

## Notes

SQL Sentry is a product of SolarWinds Worldwide, LLC. SQL Server, Windows and Azure are trademarks of Microsoft Corporation. Product names are used for identification only, and feature availability may differ between editions and releases.