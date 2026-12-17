# MIK_KR GAMES — DEAD SIGNAL (Android / Rust)

Android-targeted Rust game prototype using Macroquad. It includes touch controls: drag on the left half of the screen to move, hold the lower-right area to sprint. Keyboard controls remain available for desktop testing.

## Build an Android APK

This project includes a GitHub Actions workflow that builds an APK in the cloud. You do not need to install Rust or the Android SDK on your phone.

1. Sign in to GitHub and create a **new public repository** named `mik-kr-dead-signal`.
2. Upload the contents of this project folder to the repository (including the hidden `.github` folder).
3. Open the repository's **Actions** tab and select **Build Android APK**.
4. Press **Run workflow** and wait for the run to finish successfully.
5. Open the completed run. Under **Artifacts**, download `MIK-KR-GAMES-DEAD-SIGNAL-APK`.
6. Extract the downloaded artifact and install the `.apk` on your Android phone. Android may ask you to allow installation from that browser/file manager.

The workflow currently targets 64-bit ARM Android (`arm64-v8a`), which is supported by most modern Android phones.

## Controls

- Touch/drag on the left half: move
- Hold the lower-right area: sprint
- Tap the menu / end screen: start or retry
- WASD / arrows and Shift: keyboard fallback

## Important

This is an Android-ready source project, **not a prebuilt APK**. A successful GitHub Actions build is required to produce the installable APK. The build workflow is provided, but it has not been run or verified in this environment.
