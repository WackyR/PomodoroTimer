# Pomodoro Timer

Simple Pomodoro Timer made in Rust.

## Build a release

Install the Rust toolchain, then run:

```powershell
cargo build --release
```

On Windows, the executable is `target\release\PomoDoroTimer.exe`. To distribute
it as a zip, run:

```powershell
Compress-Archive -Path .\target\release\PomoDoroTimer.exe `
  -DestinationPath .\PomoDoroTimer-windows-x86_64.zip -Force
```

Publish the zip as a GitHub Release rather than committing build output to the
source repository. Build separately for each target operating system.
