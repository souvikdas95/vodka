# VRAM controls for the Target Display experiment

Build once with `powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\build-release.ps1 -SkipInstaller`.
Use the launcher and runtime from the same new portable build. Check the executable path in Game & Paths.
Close the launcher completely before changing variables. Start it from the same Command Prompt that sets them.
The runtime reads them once. These controls are excluded from the shader manifest identity.

| Variable | Valid input | Effect |
| --- | --- | --- |
| `LARP_VRAM_MARGIN_MB` | Whole MiB, 0 or more | Subtract from the current effective budget. Zero follows the budget exactly. A margin larger than the budget yields a zero target. |
| `LARP_VRAM_TARGET_MB` | Whole MiB, 1 or more | Set a fixed target in place of the margin. Takes priority even if Windows reduces its budget. Without a usable budget the target stays zero. |
| `LARP_VRAM_COPY_PERCENT` | Integer 1 through 100 | Replace the copy placement threshold with this percentage of the effective budget, taking priority over LARP_COPY_ADMIT_RESERVE_MB. Existing outstanding allocations still count. |

Unset or invalid values fall back individually. With all three unset, the original policy applies, including the 1/32 margin with a 160 MiB minimum and the original copy reserve logic.
A lower launch budget still limits the effective budget. A fixed target can exceed it.
This does not change the Windows budget, force allocations, or disable over-budget pressure or the separate compaction threshold.
Going above the Windows budget risks stutter, paging and device removal.

## Command Prompt examples

From the checkout root, follow the budget and leave copy placement unchanged.

```cmd
set "LARP_VRAM_TARGET_MB="
set "LARP_VRAM_MARGIN_MB=0"
set "LARP_VRAM_COPY_PERCENT="
start "" "dist\vodka-win64\vodka-launcher.exe"
```

For a more aggressive run, set `LARP_VRAM_COPY_PERCENT=95` before starting the launcher.
For a fixed 15 GiB target, set `LARP_VRAM_TARGET_MB=15360`. This can exceed the DXGI budget.
F9 shows the target and DXGI budget. Look for `VRAM experiment` in the log for parsed settings.

To reset, exit both processes, clear the variables and relaunch.

```cmd
set "LARP_VRAM_TARGET_MB="
set "LARP_VRAM_MARGIN_MB="
set "LARP_VRAM_COPY_PERCENT="
```
