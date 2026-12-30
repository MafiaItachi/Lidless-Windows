<h1 align="center">Lidless for Windows</h1>

<p align="center">
  Keep your PC awake for a set time, while an app runs, or until you switch it off.
</p>
<p align="center">
  <strong>v3.0.6</strong> · Windows 10 &amp; 11 x64 · Rust + Win32 · MIT
</p>
<p align="center">
  <a href="https://github.com/MafiaItachi/Lidless-Windows/raw/refs/heads/main/downloads/Lidless-Rust-3.0.6-Windows-x64.zip"><strong>Download for Windows</strong></a>
  &nbsp; · &nbsp;
  <a href="./Lidless-Rust-3.0.3-VM.mp4">Watch the v3.0.3 demo</a>
  &nbsp; · &nbsp;
  <a href="https://github.com/MafiaItachi/Lidless-Windows/archive/refs/heads/main.zip">Source with video</a>
</p>

<p align="center">
  <img src="./screenshots/Light-timer.png" width="342" alt="One-hour timer in the Windows light theme">
  <img src="./screenshots/Dark-timer.png" width="342" alt="One-hour timer above the tray in the Windows dark theme">
</p>

**Double-click Lidless.exe once to start in the tray.** Click the coffee cup near the clock to open Lidless. If the cup is hidden, select the **^** arrow and drag the cup beside the clock. Running Lidless.exe again opens the existing panel.

Press **Esc**, choose **Hide to tray**, click outside the panel or use **Alt+F4** to hide it without ending your session. **Quit Lidless** stops the session and exits.

**Upgrading from an earlier version?** Choose **Quit Lidless** in the old copy first. Hiding it leaves the old version running. Extract the new ZIP, start the new executable and check **Settings → About** for **3.0.6**.

### Timers and controls

The v3.0.6 panel uses smoother edges for the timer, switches and tray pointer. The controls share one bitmap with the text and Lucide icons. Windows display scaling determines their size.


Lidless runs in the notification area. Click a preset, or drag the slider and release to start the timer. Scroll up or down over the slider to move one preset per wheel notch. Scrolling to **Off** ends the session. The panel slides in from the tray and Settings expands in place. Auto appearance follows your Windows theme.

- **Timers** include 30 minutes, 1, 2, 4 or 8 hours, and unlimited mode.
- **Watch an app** keeps the computer awake until the selected process exits.
- **Battery guard** stops the session at 20% when unplugged.
- **Portable** on Windows 10 version 1703 or newer and Windows 11 x64. No installer or separate runtime is required.

> [!IMPORTANT]
> The lid option can change the active power plan on battery and AC. For a normal open-lid timer, turn off **Keep awake with lid closed** before starting. Stop the session and confirm sleep or shutdown before putting a laptop in a bag. See [power settings and recovery](#power-settings-and-recovery).

## Tray startup

* Windows sometimes starts tray apps before Explorer is ready. If registration fails, Lidless retries after 0.5, 1 and 2 seconds, then at increasing intervals up to 30 seconds. The retry timer stops after success.
* If the tray remains unavailable, Lidless shows a fallback panel and enables a taskbar button. An unresolved power recovery issue also opens the panel.
* Use `Lidless.exe --show` to open the panel immediately. Launch at login uses `--tray` and does not reopen an existing panel.
* The tray test checks registration through `Shell_NotifyIconGetRect` and exercises the panel with simulated Windows messages. Placement in the visible tray or the hidden icons menu remains a Windows user preference.

## Settings in both themes

<p align="center">
  <img src="./screenshots/Light-settings.png" width="342" alt="Expanded Settings in light mode">
  <img src="./screenshots/Dark-settings.png" width="342" alt="Expanded Settings in dark mode">
</p>

The [screenshots](./screenshots) show the Windows x64 build at 100% scaling on a plain test desktop. The light panel was opened with `--show`. The dark panel was opened using a simulated tray click.

## Windows test results

The [v3.0.6 Windows Server 2022 run](https://github.com/MafiaItachi/Lidless-Windows/actions/runs/52676733253) checked tray registration, simulated crash recovery and input in the centered and bottom-tray panels. It used Windows mouse events, sampled the pixels after each action and checked that the Dim setting was saved. All 26 Rust tests passed.

Median memory across five idle samples per state was as follows.

| Idle state | Private working set | Total working set |
| --- | ---: | ---: |
| Hidden in tray | 1.20 MiB | 9.47 MiB |
| Panel visible | 1.55 MiB | 9.82 MiB |

The total includes shared pages. The memory test used no active timer or lid override. Measurements on a laptop can differ. See [the measurement script](./measure.ps1) and [recorded values](./tests/windows-ui-3.0.6.csv).

## Demo and VM measurements from v3.0.3

The older video predates the **Hide to tray** button. The [portrait video](./Lidless-Rust-3.0.3-VM.mp4) shows a timer, Settings, automatic theme switching and live memory measurements. It was recorded in QEMU with Wine 10 at 100% scaling. A frame around 11.8 seconds shows a clipped footer during expansion. Native Windows smoothness and physical lid behavior still need verification.

| App state | Private resident memory in the VM |
| --- | ---: |
| Fresh tray | 3.04 MiB |
| Panel open | 4.45 MiB |
| Active session with Settings open | 5.03 MiB |
| Peak during motion | 6.02 MiB |

See the [test report](./CHECKS.md), [RAM samples](./memory.csv), [panel measurements](./panel-trace.csv) and [GitHub Actions workflow](./.github/workflows/windows.yml). You can [measure RAM on your PC](#check-ram-on-your-pc) with the included PowerShell script.

## Install and use

1. If you are running the previous build, stop its session and quit it first. Extract the ZIP to a regular folder and open `Lidless.exe`. The executable is unsigned. Windows may warn that the publisher is unknown. Review the source or build it yourself if unsure.
2. Click the tray cup. Open **Settings** and check **Keep awake with lid closed**. It defaults on when Windows reports a lid. Turn this off for ordinary open-lid use. Change it between sessions.
3. Click a duration or drag the thumb. The thumb follows your pointer and the highlighted label previews the nearest preset. Release to apply that preset. Press Esc during a drag to cancel it. Selecting another duration starts a new countdown. The top switch starts unlimited mode. **Off** ends the session. Windows can still turn the screen off.
4. Outside a drag, **Esc** hides the panel. Click the tray cup to reopen it. **Quit Lidless** ends the session and exits. Windows controls which icons appear beside the clock.
5. When you no longer need the app, disable **Launch at login**, choose **Off**, confirm normal sleep, and quit before deleting the files.

## Window motion

Opening the panel fades it in and slides it a short distance from the tray. Click **Settings** again while the panel is moving to reverse direction. Turning off animation effects in Windows makes the panel and slider transitions instant. Direct dragging remains available.

## Settings

- **Appearance** defaults to Auto and follows the Windows app color setting. Light and Dark are manual overrides.
- **Battery guard** stops the request at or below 20% when unplugged if Windows supplies a battery reading. If switched off it resets to on at the next launch.
- **Watch an app** follows a running process, which may outlive its window. Stop it manually if needed.
- **Shortcut** defaults to Ctrl+Alt+S for toggling unlimited mode. Choose a different shortcut if another app uses it. Tab moves between controls. Enter selects an item. Arrow keys change the duration immediately.
- **Sleep display now** asks Windows to switch off the display. **Dim on lid close** uses a temporary dimming overlay during closed-lid sessions on a single-monitor system with lid events. It does not change hardware brightness.
- **Launch at login** starts in the tray with no active session. The app stores preferences and completed session time for the week under HKCU\Software\LidlessWin. The optional startup entry is under the current user's Run key. Sound uses the Windows notification sound.

## Power settings and recovery

The lid option temporarily sets the current plan's lid action to Do nothing on both battery and AC power. This can affect other users of the plan. Avoid overlapping sessions from different accounts. Firmware or device policies may prevent lid control. The app does not override manual sleep. If setup fails, turn the lid option off to use an open-lid timer.

A helper waits when Lidless changes the lid actions to attempt recovery if the app crashes. At launch the app also checks for a saved recovery record. A power cut or terminating both processes can leave the changed lid actions in effect. Relaunch to retry. If needed, open Control Panel → Power Options → Choose what closing the lid does and check both power sources for the affected plan. Restore your preferred choices and save.

Test with noncritical work on a ventilated desk. There is no hardware heat monitor. Open the lid and choose **Off** before packing the laptop. Normal sleep restores your previous policy, which might already ignore lid closure. Confirm that the laptop has actually gone to sleep or shut it down before transport.

## What's included

This release keeps the 2.1 registry keys, shortcuts and recovery record. If you used Launch at login, switch it off in the old copy and enable it in the new folder. The source ZIP contains the v3.0.3 portrait recording Lidless-Rust-3.0.3-VM.mp4 at the top level. Use [DOWNLOADS.sha256](./DOWNLOADS.sha256) to verify the Windows ZIP and the demo. [SHA256SUMS.txt](./SHA256SUMS.txt) covers the extracted executable.

## Build the Rust source

The release uses Rust 1.85.0, Cargo, the x86_64-pc-windows-gnu target, MinGW-w64 POSIX GCC and windres on Linux. The application code is Rust with Win32 FFI. The linker and resource compiler come from MinGW. Use the supplied script to set the entry point and link icons.

```sh
rustup toolchain install 1.85.0 --profile minimal --target x86_64-pc-windows-gnu
rustup override set 1.85.0
rustc --edition 2021 --test tests/policy.rs -o unit
./unit
rustc --edition 2021 --test tests/slider.rs -o slider-test
./slider-test
rustc --edition 2021 --test tests/shape.rs -o shape-test
./shape-test
rustc --edition 2021 --test tests/tray.rs -o tray-test
./tray-test
rustc --edition 2021 --test tests/transition.rs -o panel-test
./panel-test
bash build.sh
```

Cargo.lock pins the Windows bindings. Cargo fetches them on the first build. Compiled Lucide masks and tray icons are included. Run generate.sh only to rebuild the assets with CairoSVG and ImageMagick. For the separate recovery test, build with the simulation feature as shown in .github/workflows/windows.yml. Use the normal build for your laptop. The workflow includes a Windows idle measurement, tray integration checks and a simulated crash test.

## Check RAM on your PC

Start the extracted app. Open Windows PowerShell in the same writable folder and run this command if local scripts are permitted.

```powershell
.\Measure-RAM.ps1 -Seconds 30
```

Hide the panel with Esc for a few seconds, reopen it, start a timer and expand Settings. The script samples roughly once a second. It includes each Lidless process launched from that folder, including the recovery helper when active. The timestamped RAM CSV records the process count, private working set and total working sets. Shared pages can count twice when adding totals. The script leaves the app running. Choose Off to end the timer.

## Credits and license

This independent Windows adaptation is based on [Lidless by Anuj Kumar](https://github.com/Anuj-er/Lidless). The original copyright notice is included in the [MIT license](./LICENSE). The tray and panel use [Lucide icons](https://lucide.dev/). See the [icon license](./Lucide-LICENSE.txt).
