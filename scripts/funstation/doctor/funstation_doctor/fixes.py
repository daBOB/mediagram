"""What the doctor does to the box, and the words for it."""
from .policies import WifiStep
from .readings import audio_stuck_signs, mixer_threads

BOOT_WAIT = 120  # seconds to wait for Android's sys.boot_completed
BOOT_POLL = 2
SETTLE = 10      # seconds after boot before judging the restart

RESTARTED = "Restarted Android"
FRESH_SIGNAL = "Sent the TV a fresh audio signal"
DOING = {"android-sound": "Restarting Android", "tv-sound": "Sending the TV a fresh audio signal"}
WIFI = {  # step: (while it runs, once it ran)
    WifiStep.RECONNECT: ("Reconnecting Wi-Fi", "Reconnected Wi-Fi"),
    WifiStep.RADIO_CYCLE: ("Turning the Wi-Fi radio off and on", "Turned the Wi-Fi radio off and on"),
    WifiStep.RELOAD_DRIVER: ("Reloading the Wi-Fi driver", "Reloaded the Wi-Fi driver"),
}


def restart_android(box, clock) -> bool | None:
    """Restart the whole WayDroid session: restarting only the audio HAL hangs it for good.

    Returns whether Android booted and its sound is not stuck 10 seconds later;
    None when its sound can't be read then, which says nothing either way.
    """
    package = box.top_app()
    in_front = box.android_in_front()
    box.session_stop()
    box.session_restart()
    deadline = clock.now() + BOOT_WAIT
    booted = box.boot_completed()
    while not booted and clock.now() < deadline:
        clock.sleep(BOOT_POLL)
        booted = box.boot_completed()
    if in_front is not False:  # unknown counts as yes: Android is what the TV usually shows
        box.bring_android(package)
    if not booted:
        return False
    clock.sleep(SETTLE)
    threads, sinks = mixer_threads(box.audio_flinger()), box.sink_inputs()
    if not threads or sinks is None:
        return None
    return not audio_stuck_signs(threads, sinks).all_three


def wifi_step(box, step: WifiStep) -> tuple[str, bool]:
    """Runs one escalation step; returns what was done and whether the command succeeded."""
    action = {WifiStep.RECONNECT: box.nmcli_connect, WifiStep.RADIO_CYCLE: box.radio_cycle,
              WifiStep.RELOAD_DRIVER: box.reload_driver}[step]
    return WIFI[step][1], bool(action())


def fresh_tv_signal(box) -> bool | None:
    """Suspends and resumes the HDMI sink so the TV gets a new audio stream.

    None: sent, but only the TV knows whether it helped. False: no HDMI output found.
    """
    sink = box.hdmi_sink()
    if sink is None:
        return False
    box.suspend_toggle(sink)
    return None
