# Web fullscreen preference

The Web setting requests fullscreen from the click that starts its confirmation
preview. The preview commits the saved preference only after Keep. Startup
remains windowed because browsers require a user gesture; a saved `true`
preference survives reload without an automatic fullscreen request.

## Browser-shim acceptance

On 2026-11-17, headless Chromium loaded the release WebGL artifact and current
shared assets from an in-memory localhost server. The shim replaced
`requestFullscreen` and `exitFullscreen`, tracked the simulated fullscreen
element, and did not take over the desktop. The page viewport was 1920×1080; the
host embedded the canvas at 1200×675. The shim cannot establish behavior of a
real browser's permission policy or fullscreen UI.

| Flow | Result |
| --- | --- |
| Accepted request | The click called `requestFullscreen`; the app detected the canvas in fullscreen and enabled the confirmation controls. |
| Revert | Called `exitFullscreen`, returned to windowed and left the preference unset. |
| Keep | Saved `fullscreen: true` only after Keep. |
| Reload | Made no fullscreen request at startup; the canvas stayed windowed and the saved `true` preference remained. |
| Rejected Promise | The app left the canvas windowed, closed the preview after its rejection check and did not write a preference. The shim handled the expected rejected Promise without a console error. |
| 15-second timeout | Reverted the accepted fullscreen state to windowed and did not write a preference. |

The accepted confirmation screen is [captured here](ui_web_fullscreen_preview.png).
The test completed without page errors or console errors. The WebGL release
build succeeded. Native checks are recorded with the implementation commit.
