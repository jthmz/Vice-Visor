# Vice Visor · Session replay

Open [vice-recorder.html](../tools/vice-recorder.html) from your local copy of the project in a current browser. It opens with a **synthetic example**. Choose **Open CSV** or drop an existing session CSV onto the outlined area. The page works offline with no installs, browser storage or uploads. Opening the page starts no recording.

## Try it without running a game

From PowerShell in the repository root, run the following to write six minutes of invented readings instantly.

```powershell
.\tools\Record-Session.ps1 -Demo -OutputDirectory $env:TEMP
```

The script prints the new file's location. Drop that `example-*.csv` onto the viewer. Keep the filename prefix so the page labels it as an example. It uses the same columns as a real recording.

## Record an ordinary session

Use Windows PowerShell 5.1 or PowerShell 7 on Windows, running as your usual user. Once the game is already open, use **one** of these commands.

```powershell
# Default process name is vodka. Sample about every three seconds for up to two hours.
.\tools\Record-Session.ps1

# Choose a process name and a shorter window. The .exe suffix is optional.
.\tools\Record-Session.ps1 -GameName vodka.exe -Minutes 10 -IntervalSeconds 5

# For multiple matching processes, substitute the PID from Task Manager's Details tab.
.\tools\Record-Session.ps1 -GameId 1234 -SkipGpu
```

Press **Ctrl+C** to stop early. Recording ends when that process exits or the time limit arrives. Use `-Minutes` from 1 to 240 and `-IntervalSeconds` from 2 to 60. Reading counters takes time, so actual intervals can be longer. The script never starts the game, changes its settings or requests administrator privileges.

By default each run creates a new `session-*.csv` under `%LOCALAPPDATA%`. The terminal prints its exact location. Use `-OutputDirectory` to choose an existing local folder. If you want the file to stay on this PC, keep it outside folders synced by cloud services. Recordings include timestamps with the local UTC offset and numeric readings. They omit process names, account names, paths and game content. The file is flushed after every row and limited to 4 MiB or at most 7,200 live samples. New runs never overwrite old files. Remove recordings you no longer need.

## Follow a moment across the charts

Select **Low** for available RAM, then look across at game working set and GPU memory for the same moment. Move the pointer along a graph or use the time slider and arrow keys to compare nearby samples. **Peak** jumps to the highest recorded value in that row. Each chart uses its own vertical scale. Open the file again to see later samples.

| Reading | What it tells you |
| --- | --- |
| CPU load | Average use across the whole machine. A single busy CPU core can hide in this average. |
| GPU load, power, temperature and clock | Measurements from NVIDIA device 0. GPU watts cover the selected device only. They cannot tell you the wattage drawn from the wall. |
| Available RAM | Physical memory Windows can make available, including reclaimable cache. |
| Game working set | Physical memory currently resident for the process, including shared pages. |
| Game private | Private memory committed for that process. Some pages can be outside physical RAM. |
| Free commit | Remaining system commitment capacity. It depends on the Windows commit limit and committed memory. |
| GPU memory used | Device memory usage across applications on that GPU. Extra system RAM does not increase the GPU's physical capacity. |

Memory values in the CSV are MiB. The viewer divides by 1,024 to display GiB. The optional GPU query uses the system copy of `nvidia-smi.exe` and may describe a different GPU on a multi-GPU PC. Use `-SkipGpu` to omit it. Missing counters and unsupported GPU readings show as gaps or dashes. An unavailable reading never becomes a zero.

The viewer accepts the original, unmodified 11-column recorder format with ISO timestamps, up to 4 MiB and 12,000 sample lines. It reports malformed, duplicate or out-of-order rows and skips an incomplete last row. If no usable readings remain, it keeps the last valid charts.

**These charts cannot diagnose a shutdown.** Brief spikes can fall between readings. A sudden power loss can also interrupt the last write. A final recorded value is only the last sample that reached the file. Use existing recordings to explore timing without trying to reproduce a crash.

## Run the offline tests

From the repository root, run `node scripts/tests/vice-recorder.cjs`. It checks the viewer with synthetic inputs, including missing GPU values, damaged rows, size limits and chart navigation. No browser or game is required.

With PowerShell 7 (`pwsh`) installed, run `node scripts/tests/vice-recorder.cjs -Demo` to also generate a temporary example, verify all 121 samples in the viewer and remove it. Both commands skip live monitoring.
