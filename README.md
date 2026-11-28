<h1 align="center">Angry IP Scanner 3 - Network Scanner and Port Probe Utility for Windows 10/11</h1>

<p align="center"><i>Angry IP Scanner 3 is a fast, cross-platform network scanner used by network admins, sysadmins, and home-lab operators for host discovery and port probing. This page covers requirements, configuration paths, CLI flags, shortcuts, and fix steps for the Windows build.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-44cc11?style=flat" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2b8a3e?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-1f6feb?style=flat" alt="Version 2026.1"></p>

<p align="center"><img src="./assets/cover.png" alt="Angry IP Scanner 3 on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://rainwindrepo2007.github.io/angry-ip-scanner-3/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## Table of Contents

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#mode-comparison">Mode Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Angry IP Scanner 3 sends ICMP echo, TCP, and UDP probes to address ranges you specify, then reports which hosts respond along with hostname, MAC vendor, TTL, and RTT. It runs on the JVM and ships a launcher plus a separate CLI entry point for scripting.

### What It Does

Scans an IP range or subnet, resolves hostnames and MACs for live hosts, probes selected TCP ports, and writes results to CSV, TXT, XML, or the on-screen table. Ping method, port list, and threading are configurable before and during a scan.

### Who It Is For

Network engineers auditing subnets, IT admins verifying DHCP leases and VLAN membership, security testers doing pre-engagement discovery, and power users tracking what is live on a home or office LAN. The GUI suits ad-hoc use; the CLI suits scheduled inventory jobs.

### What Ships in the Build

The Windows installer bundles the GUI scanner, the `ipscan` CLI entry point, bundled JRE options, and the standard output renderers (CSV, TXT, XML). Feeder and fetcher selections determine which probe modules run per host.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 1809 (x64) | Windows 11 23H2 (x64) |
| CPU | Dual-core 1.6 GHz | Quad-core 2.5 GHz or better |
| RAM | 2 GB | 4 GB or more for /16 scans |
| Display | 1024x768 | 1920x1080, DPI-aware |
| Storage | 150 MB free | 500 MB free for result exports |
| Network | Wired or Wi-Fi adapter with ICMP allowed | Wired Gigabit for large sweeps |

## Key Features

* **Range Scanning** , accepts CIDR, dash ranges, comma lists, and hostname feeds to build the target set.
* **Multi-Method Probing** , combines ICMP, TCP SYN/connect, and UDP probes per host so firewalled hosts still answer.
* **Port Probing** , probes a configurable TCP port list per host and reports open/closed state inline.
* **Hostname and MAC Resolution** , resolves reverse DNS and reads the ARP cache to attach MAC vendor strings.
* **Result Export** , writes CSV, TXT, and XML files from the GUI or CLI for downstream inventory tools.
* **Threading Controls** , tunes feeder, fetcher, and thread-count pools to trade scan speed against network load.
* **Fetcher Plugin Model** , enables built-in fetchers (ping, ports, hostname, MAC, NetBIOS) per scan profile.
* **CLI Entry Point** , drives headless scans with `-f`, `-o`, and `-p` flags suitable for Task Scheduler.

## Configuration

### Configuration files and folders

| Path | Purpose |
|------|---------|
| `%APPDATA%\Angry IP Scanner\` | Per-user settings root, scan profiles, and recent ranges |
| `%APPDATA%\Angry IP Scanner\preferences.xml` | GUI preferences: language, theme, default feeder/fetcher |
| `%APPDATA%\Angry IP Scanner\favorites.xml` | Saved IP ranges and named favorites tree |
| `%LOCALAPPDATA%\Angry IP Scanner\logs\` | Rolling log files for scan sessions and errors |
| `%PROGRAMDATA%\Angry IP Scanner\` | Machine-wide defaults applied when per-user config is absent |
| `%LOCALAPPDATA%\Temp\ipscan\` | Transient scan cache and export staging directory |

### Key settings

| Setting | Default | Notes |
|---------|---------|-------|
| Ping method | ICMP + TCP | Switch to TCP-only when ICMP is filtered by the host firewall |
| Thread count | Auto (16) | Raise on wired LAN, lower on congested Wi-Fi |
| Ping timeout | 1000 ms | Decrease to 200 ms for fast local sweeps |
| Retry count | 3 | Zero means single-shot probes and faster scans |
| Default port list | 80, 443, 22, 21, 8080 | Edit per scan profile or override with `-p` |
| Update check | On launch | Disable for air-gapped or metered networks |
| Log level | INFO | Set to DEBUG under `%LOCALAPPDATA%` logger config for diagnosis |

## Mode Comparison

| Mode | Probe Method | Typical RTT | Hosts/sec (wired, /24) | Best For |
|------|--------------|-------------|------------------------|----------|
| ICMP Ping | Echo request | ~1 ms | ~250 | Open LANs where ICMP is permitted |
| TCP SYN | Half-open to port list | ~2 ms | ~180 | Firewalled hosts, fast and quiet |
| TCP Connect | Full handshake | ~3 ms | ~140 | Hosts behind strict ACLs, logs friendly |
| UDP Probe | Datagram to selected port | ~5 ms | ~90 | Service discovery on well-known UDP ports |
| Combined | ICMP plus TCP fallback | ~2 ms | ~200 | General inventory where some hosts drop ICMP |

## Keyboard Shortcuts

| Action | Shortcut |
|--------|----------|
| Start scan | `F5` |
| Stop scan | `Shift+F5` |
| New scan / reset range | `Ctrl+N` |
| Open favorites | `Ctrl+F` |
| Export results | `Ctrl+E` |
| Copy selected rows to clipboard | `Ctrl+C` |
| Select all visible rows | `Ctrl+A` |
| Toggle details pane | `Ctrl+D` |
| Open preferences | `Ctrl+,` |
| Reload scan configuration | `Ctrl+R` |

## Command-Line Options

| Flag | Argument | Purpose |
|------|----------|---------|
| `-f` | `range` | Feeder range in CIDR, dash, or comma form (e.g., `192.168.1.0/24`) |
| `-o` | `file` | Output file path; format inferred from extension (`.csv`, `.txt`, `.xml`) |
| `-p` | `list` | Comma-separated TCP port list to probe per host |
| `-t` | `ms` | Ping timeout in milliseconds |
| `-r` | `count` | Retry count per host |
| `-s` | `level` | Log verbosity: `0` quiet, `1` normal, `2` debug |
| `-n` | `none` | Suppress hostname resolution for faster sweeps |
| `-c` | `mode` | Probe mode: `icmp`, `tcp`, `udp`, `combined` |

```bash
ipscan -f 192.168.1.0/24 -p 22,80,443 -t 500 -r 2 -o results.csv -s 1
```

| Exit Code | Meaning |
|-----------|---------|
| `0` | Scan completed, results written |
| `1` | Invalid arguments or unreadable config |
| `2` | No hosts reachable (all probes timed out) |
| `3` | Output file could not be written |

## Troubleshooting

### Scan finds zero hosts on a known-live subnet

Every probe reports timeout even though devices respond to `ping` from a shell. The host firewall or NIC profile is likely blocking outbound probes.

1. Confirm Windows Network Profile is set to Private, not Public, for the active adapter.
2. Allow `ipscan.exe` through Windows Defender Firewall for Private networks.
3. Switch probe mode from `icmp` to `combined` or `tcp` to bypass ICMP filters.
4. Lower ping timeout to `300` ms and retry count to `1` for a quicker pass.
5. Verify the JVM has raw-socket permission by running the scanner elevated once.

### MAC address column shows blanks

Reverse DNS resolves but MAC vendor strings remain empty on responder rows.

1. Ensure the scan runs on the same L2 segment as the targets; routed subnets will not yield MACs from local ARP.
2. Populate the ARP cache first with a helper ping sweep, then rescan.
3. Confirm the fetcher list includes MAC resolution in Preferences.
4. Avoid running the scanner inside a VM with NAT networking; bridge the adapter instead.

### GUI launches but the table stays empty on Windows 11

The window opens, the progress bar advances, but no rows appear after completion.

1. Reset user config by renaming `%APPDATA%\Angry IP Scanner\` and relaunching.
2. Update to the current build; older Java-based builds hit rendering bugs on Windows 11 DPI scaling.
3. Set compatibility mode to System DPI scaling in the `.exe` properties.
4. Check `%LOCALAPPDATA%\Angry IP Scanner\logs\` for exceptions tied to the table renderer.

### CLI scan exits with code 3 on scheduled runs

Task Scheduler runs `ipscan` and the export file never appears. The output path usually lacks write permission for the service account.

1. Point `-o` at a path the scheduler account can write, such as `C:\ProgramData\ipscan\exports\`.
2. Pre-create the directory and grant Modify permission to the task identity.
3. Remove spaces from the output path or wrap the argument in quotes.
4. Log the run with `-s 2` and inspect the tail of the log for the file-write exception.

## FAQ

### Why does a host appear as down but respond to pings from another machine?

Probe path and firewall rules differ per source. If `ping` from your workstation works but a scan from the same host reports timeout, an intermediate filter, corporate endpoint agent, or asymmetric routing is dropping the crafted probe packets. Switch to `combined` mode and re-run before concluding the host is offline.

### Does the scanner modify anything on the target hosts?

No. Angry IP Scanner 3 only sends ICMP echo, TCP SYN/connect, and UDP datagrams to the configured ports, then reads ARP and DNS responses. It does not log in, enumerate credentials, or write to targets. Ports are probed read-only and connections are closed immediately.

### Can I keep multiple scan profiles for different subnets?

Yes. Each named range is saved under `favorites.xml` along with its feeder, fetcher, port list, and timeout overrides. Use the Favorites pane to switch between profiles, or pass the saved range name to the CLI with `-f` to run the same profile headlessly.

## Notes

Angry IP Scanner is an open-source project maintained by its original author; Windows 10 and Windows 11 are trademarks of Microsoft Corporation. Java and the JVM are trademarks of Oracle. All product names are used for identification only.