# Lidless 3.0.6 verification

The [Windows build and desktop checks](https://github.com/MafiaItachi/Lidless-Windows/actions/runs/52676733253) tested the 85,504-byte x64 executable identified in SHA256SUMS.txt. The [previous build](https://github.com/MafiaItachi/Lidless-Windows/actions/runs/52676003718) provided the visual baseline.

- All 26 Rust tests passed. New tests cover edge symmetry, antialiasing and border coverage from 96 to 240 DPI.
- The Windows Server 2022 runner checked tray registration and simulated crash recovery. It launched the light panel in the center and the dark panel at the bottom tray. In both it checked the main switch, preset selection, drag, scrolling, Settings expansion, Dim and battery guard. The tests sample rendered pixels after Windows mouse input.
- The screenshots show idle, timer and expanded Settings at 100% scaling. The runner forced each theme in turn and left the lid action disabled. Physical lid operation, automatic theme switching and other desktop scale settings were outside this visual test.
- The memory readings in tests/windows-ui-3.0.6.csv were taken before the screenshot and input tests with no timer running.

---

# Lidless 3.0.5 verification

The [v3.0.4 baseline](https://github.com/MafiaItachi/Lidless-Windows/actions/runs/52539915159) reproduced the frozen Keep awake switch on Windows Server 2022. The [additional checks](https://github.com/MafiaItachi/Lidless-Windows/actions/runs/52540313200) logged stale pixels for the slider, Dim and battery guard. The Dim preference changed in the registry while its switch stayed white. The follow-up baseline logged mismatches without failing the job so it could examine the other controls.

The [3.0.5 build and Windows checks](https://github.com/MafiaItachi/Lidless-Windows/actions/runs/52540566947) tested the 84,480-byte x64 executable identified in SHA256SUMS.txt. The panel explicitly submits updated pixels after input and combines pending redraws. The wheel adjusts time over the slider, including fractional input.

- All 24 Rust tests passed, including wheel direction, fractional deltas and limits.
- The Windows job verified the tray lifecycle and simulated crash recovery. It tested the centered panel and a bottom-tray panel opened with a simulated tray callback.
- Windows mouse events toggled Keep awake, selected one hour, dragged to four hours, switched off, expanded Settings, toggled Dim and battery guard, collapsed Settings and scrolled to 30 minutes and back to Off. Tests checked the resulting colors on screen, panel height and the saved Dim preference.
- The runner used open-lid sessions. Physical lid behavior, actual system sleep and hardware-specific touchpad behavior remain untested. See tests/windows-input-3.0.5.csv for idle readings.

---

# Lidless 3.0.4 verification

[Windows CI run](https://github.com/MafiaItachi/Lidless-Windows/actions/runs/52502076257) built the 83,968-byte Windows x64 executable, ran 23 Rust tests and passed the separate simulated crash recovery check. SHA256SUMS.txt identifies the packaged executable.

## Notification area

The test launched the executable with no arguments on Windows Server 2022. Windows returned S_OK from Shell_NotifyIconGetRect at all eight checkpoints.

| Check | Expected panel | Result |
| --- | --- | --- |
| First launch | Hidden | Passed |
| Simulated tray left click | Visible | Passed |
| Hide to tray button | Hidden | Passed |
| TaskbarCreated message | Hidden | Passed |
| Second launch | Visible | Passed |
| Close request | Hidden | Passed |
| Reopen from tray | Visible | Passed |
| Esc | Hidden | Passed |

The explicit Quit command ended the process. The test used real shell registration and simulated input and taskbar messages. It did not restart Explorer, pin the icon, exercise physical laptop hardware, or confirm icon placement on a particular user's Windows 10 or 11 desktop.

The idle samples in tests/windows-tray-3.0.4.csv show 1.22 MiB private and 9.32 MiB total working set while hidden, and 1.58 MiB private and 9.66 MiB total while open. These figures are specific to the CI worker.

---

# Historical verification for Lidless 3.0.3

## Panel motion

- Opening uses a 180 ms fade and a 10-unit slide from the tray side. Settings expands over 240 ms and collapses over 210 ms. These are target durations after the first frame. A busy computer can take longer.
- The app clips the expanded panel and moves the footer. Text stays at its original scale. The app uses one rendered panel with a temporary strip of pixels during resizing. That strip and the panel animation timer are released when motion ends.
- Clicking Settings again during a transition reverses it from the last displayed height. The first frame is prepared before showing the window. When Windows client-area animations are disabled, the layout changes immediately.

## Automated checks

Four transition tests cover timing, bounds at 48–480 DPI, tray positioning and reversal. Five slider tests cover dragging, release and interrupted motion. Nine timer and power tests cover battery behavior and policy restoration. Build commands are in README.md. The workflow includes a separate Windows simulation test.

The x64 executable is unsigned and 82,432 bytes. The source ZIP includes the portrait video at the top level. Light.png and Dark.png are frames from it. The tests/frames folder contains historical observations from 3.0 and 3.0.1.

## VM results

The executable was run in a QEMU Linux guest using Wine 10 with X11 compositing. At 150% scale a separate test reversed both expansion and collapse after 95 ms, hid the panel mid-transition and reopened it. All six checks ended at the expected 410 or 917 pixel height. Two tray reopens moved from y=33 to y=48 through intermediate positions. The process responded to a final check and exited normally.

The 25-second MP4 shows the actual app at 100% scale. The video crops the virtual desktop around the panel and enlarges it for portrait viewing. The graph underneath shows app memory. The 30 fps export repeats frames to preserve timing from 333 samples (about 13 per second). The VM limits the motion visible in the recording. Open, expand, collapse, drag to 2 hours, Auto switching from light to dark, tray reopen and Off were observed.

The visible panel moved between 273 and 611 pixels. No all-black flashes appeared at five sampled locations. An intermediate capture around 11.8 seconds shows the bottom of the panel clipped during expansion. This was also seen at 150% scale. The cause could not be isolated to the app or the guest compositor. Native Windows smoothness and physical lid behavior have not been verified.

The panel-trace.csv file uses desktop pixels before cropping. Theme, active indicator, slider thumb center and visible height are estimated from screen colors. Zeros during tray or fade mean no measurement. Window geometry is intentionally larger than the visible panel during the reveal.

## RAM

The measurements in memory.csv are in KiB. The graph uses Private_Clean plus Private_Dirty in the app process's guest smaps_rollup. This includes Wine pages in the app process and excludes separate guest services and the recorder. The test used an open lid and no recovery helper.

| State | 100% scale | 150% scale, separate run |
| --- | ---: | ---: |
| Fresh tray | 3.04 MiB | 3.16 MiB |
| First open | 4.45 MiB | 5.19 MiB |
| Settings open, active session | 5.03 MiB | 6.55 MiB |
| Sampled peak during motion | 6.02 MiB | 8.93 MiB |

The 2–3 MiB target remains unverified on Windows. The short-lived row cache scales with the panel's pixel dimensions. Measure-RAM.ps1 can sample memory on a Windows PC.
