# Gauge (working name)

**Is the hardware healthy?** The rest of the suite shows what runs; Gauge shows what it runs on:
battery, disk and heat.

Repository, when there is one: `7ucardie/Gauge`. Crate: `patina-gauge`. Program: `gauge`.

## What it reads

| What | From |
|---|---|
| Battery: cycles, capacity against design, condition, charger | `ioreg` (AppleSmartBattery), `system_profiler SPPowerDataType` |
| Disks: SMART status, wear, spare, hours | `diskutil info`, the NVMe SMART log through IOKit |
| Heat and fans: is the Mac throttling, fan speed | `pmset -g therm`, IOKit sensors where macOS shows them |
| Memory pressure and swap | `memory_pressure`, `sysctl vm.swapusage` |

## Rules

- It looks: no fan control, no battery charge limits, no tests that write to a disk.
- A sensor macOS does not show on this model is "not available", never a guess.
- No network, no daemon. `gauge --json` answers and exits.

## Links

Out: the Mac is throttling → Inspect in Redline, sorted by CPU; swap is large → Redline by memory;
a disk is worn or full → Inspect in RustDU; the disk is failing → Show in Spare (is there a backup).

## Open questions

1. Is this the suite's subject? "What runs on your Mac" is software. Gauge earns its place only through
   the links: a slow Mac is sometimes a hot or worn one.
2. Apple silicon shows few sensors without private interfaces. What is left may be too thin for an app;
   then battery and disk health become two rows in Redline's and RustDU's inspectors instead.
3. The name.
