---
title: "Measure Spieltisch's frame rate on the funstation through the WebView's DevTools socket, not gfxinfo"
author: Andre
date: 2026-12-10
branch: feat/funstation-avatars
id: l-d9fc2d99
scope: repo
status: active
src: agent
---

## Decided
2026-12-11, measuring the 3D stages at 4K: read the TV page's own requestAnimationFrame timing (what the stages' adaptive scale judges by) over Chrome DevTools, and the canvas's drawing-buffer size, which shows the scale it settled at.

## Tried and ruled out
- dumpsys gfxinfo: reported a 69 ms median with 100 % "janky" frames while the page ran 60 fps; on WayDroid it counts latency through the compositor, not throughput.
- Watching the game as a TV client from the dev box: the host refuses a second TV ("Der Fernseher-Bildschirm läuft nur auf der Box"), so a bot script cannot follow the TV's scene; read it from the page instead.

## Watch out
- The page's rAF runs at up to 120 Hz there: frames come at 8.3 / 16.7 / 25 ms steps.
- A screenshot can mislead: Zündstoff's flat stand-in figures are pictures of the avatars and look like 3D at a glance. Check the console for "avatar <id>" warnings.
- GPU memory: VRAM is the 1 GiB carve-out and fills at once; read GTT (mem_info_gtt_used) for what a game adds.

In the code:
- socket: `sudo -n waydroid shell -- cat /proc/net/unix | grep devtools` → `@webview_devtools_remote_<pid>`
- forward (on the funstation): `sudo -n nsenter -t $(sudo -n lxc-info -P /var/lib/waydroid/lxc -n waydroid -p -H) -n socat TCP-LISTEN:9222,bind=<android eth0 ip>,fork,reuseaddr ABSTRACT-CONNECT:webview_devtools_remote_<pid>`; from the dev box `ssh -fN -L 9222:<android ip>:9222 -o HostKeyAlias=192.168.0.43 mediagram@192.168.0.42`
- then CDP Runtime.evaluate (awaitPromise) on the /tv page: count rAF deltas for a few seconds, read canvas.width/height; Console.enable replays earlier "render scale" lines
- screenshot: `spectacle -b -n -f -o /tmp/shot.png` with XDG_RUNTIME_DIR=/run/user/1000 WAYLAND_DISPLAY=wayland-1
- GPU memory: /sys/class/drm/card[0-9]/device/mem_info_{vram,gtt}_used; busy: gpu_busy_percent
